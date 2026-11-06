//! Vectors of two `f32`: the cross product, a unit vector from an angle, the
//! length and its octagonal approximation, the difference and the
//! perpendicular.
//!
//! Ports all six functions of `core2/1ECBB80.c` (the mapping calls the unit
//! `ml_vec2`), in the order of the original. They are the 2D counterpart of
//! [`crate::math::vec3`] and follow its conventions: a destination is a `&mut`
//! argument, the sources are `&` arguments, the components are written in the
//! original's order, and the float operations keep the grouping and operand
//! order of the C (R-4.5a). The angle is in degrees; the sine and cosine come
//! from [`crate::math::trig`] (which reads the installed sine table, D-18).
//! The module has no state.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800F2290` | [`cross`] |
//! | `func_800F22B4` | [`set_direction_from_angle`] |
//! | `func_800F22EC` | [`length`] |
//! | `func_800F2320` | [`octagon_length`] |
//! | `func_800F2388` | [`subtract`] |
//! | `func_800F23AC` | [`set_perpendicular`] |
//!
//! # Types
//!
//! The original passes plain `f32[2]` arrays (the C has no 2D vector type; the
//! pointers are typed `u8 *` or `f32 *`, and three functions declare the
//! array as `f32[3]` although they read two floats). The port gives the pair
//! a small struct with named components, [`Vec2`] (catalogue entry `Vec2`),
//! as [`crate::math::vec3`] does for its vectors. The in-memory layout is not
//! modelled; the components keep the order x, y.
//!
//! The functions are free functions with the destination as an argument, not
//! methods, like the vector library they belong to ([`crate::math::vec3`],
//! with which the mapping groups this TU), so that the two read alike (author
//! 2026-11-06). [`crate::math::vec3::xz_to_vec3`] takes a [`Vec2`] as well.
//!
//! # Equivalence decisions
//!
//! - **`func_800F22EC`** is declared `void` and drops the square root, but
//!   its caller (`core2/1EEF790.c`) declares it `f32` and uses the value
//!   the build leaves in `$f0`. The port returns it as the length
//!   ([`length`]), as [`crate::math::vec3::length_xz`] does for its twin.
//! - **`func_800F2388`** and **`func_800F23AC`** have no declared type (K&R
//!   `int`) and return nothing meaningful; the port returns nothing.
//! - **The octagon factor.** The C writes `0.41421357f` (the tangent of 22.5
//!   degrees, `sqrt(2) - 1`) as a literal in `func_800F2320`; the mapping
//!   evidence calls it a constant, `D_80125EE0`. By R-1.10 a literal of the C
//!   is code, so the port has it as a constant with that alias.
//! - **Stores before a trap.** [`set_direction_from_angle`] calls the sine
//!   first and stores after, so an angle whose number of turns leaves the
//!   `i32` range (about 7.7e11 degrees) stops the game before the first
//!   store; the port panics in the same place and writes nothing.
//! - **Aliasing.** The original would tolerate a destination that is also a
//!   source in [`subtract`] (each component is read before it is written) but
//!   not in [`set_perpendicular`] (it would read the overwritten x); no
//!   caller aliases either (`core2/1EEF790.c`, `overlays/db/shift.c`,
//!   `overlays/ch/waterfall/fx.c` pass separate local arrays). A Rust
//!   function cannot take the same vector as `&mut` and `&`; a caller that
//!   wants it copies the source first.
//! - **Subnormal results (B-10).** The console flushes a subnormal result to
//!   zero, the PC keeps it; `docs/DEVIATIONS.md` §5 lists the functions of the
//!   module for which the specification finds a difference, with their
//!   reachability.
//! - **NaN and subnormal operands (B-7)** stop the game on the console; the
//!   Rust code computes a value. They cannot arise from arithmetic in a
//!   running game, and the specification keeps them out of the ranges
//!   (category A of the findings report).
//!
//! # Functions without a caller
//!
//! [`octagon_length`] (`func_800F2320`) has no caller in the game (decomp
//! `dd255b2`); its doc says so.

use crate::math::scalar::abs_f32;
use crate::math::trig::sin_cos_degrees;

/// A vector of two `f32`: a point or an offset in a plane (the map texture
/// plane of `overlays/db/shift.c`, the 2D spring of `core2/1EEF790.c`), or a
/// direction in the XZ plane.
///
/// `PartialEq` compares the components as floats (`-0.0 == 0.0`, a NaN is
/// unequal to everything).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vec2 {
    /// First component.
    pub x: f32,
    /// Second component.
    pub y: f32,
}

impl Vec2 {
    /// The zero vector.
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };

    /// A vector from its components.
    pub const fn new(x: f32, y: f32) -> Vec2 {
        Vec2 { x, y }
    }
}

/// The factor of the octagonal length: the tangent of 22.5 degrees,
/// `sqrt(2) - 1`, written as a literal in the C.
#[doc(alias = "D_80125EE0")]
const OCTAGON_FACTOR: f32 = 0.414_213_57;

/// The 2D cross product `a.x * b.y - a.y * b.x`: the signed area of the
/// parallelogram of the two vectors. `overlays/db/shift.c` uses it to solve
/// for the coordinates of a point along two axes.
#[doc(alias = "func_800F2290")]
pub fn cross(a: &Vec2, b: &Vec2) -> f32 {
    (a.x * b.y) - (a.y * b.x)
}

/// Sets `out` to the unit vector of an angle in degrees: `x` is the sine and
/// `y` the cosine.
///
/// # Panics
///
/// If the angle's number of turns does not fit an `i32` (about 7.7e11
/// degrees), or if no sine table is installed (see [`sin_cos_degrees`]).
/// Nothing is written then.
#[doc(alias = "func_800F22B4")]
pub fn set_direction_from_angle(out: &mut Vec2, angle: f32) {
    let direction = sin_cos_degrees(angle);
    out.x = direction.sin;
    out.y = direction.cos;
}

/// The length of a vector, `sqrt(y² + x²)`.
///
/// The C is declared `void` and drops the root; the value stays in the float
/// result register and the one caller uses it (see the module documentation).
#[doc(alias = "func_800F22EC")]
pub fn length(vec: &Vec2) -> f32 {
    let y = vec.y;
    let x = vec.x;
    ((y * y) + (x * x)).sqrt()
}

/// An approximation of the length without a square root: the sum of the
/// absolute components minus the smaller one times `sqrt(2) - 1`, which is
/// the larger component plus 0.5858 times the smaller. It is exact on the
/// axes and up to 15.9 percent too long (at about 30 degrees from an axis;
/// 12 percent on the diagonals).
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800F2320")]
pub fn octagon_length(vec: &Vec2) -> f32 {
    let abs_x = abs_f32(vec.x);
    let abs_y = abs_f32(vec.y);
    let smaller = if abs_x < abs_y { abs_x } else { abs_y };
    abs_x + abs_y - smaller * OCTAGON_FACTOR
}

/// `out = a - b`.
#[doc(alias = "func_800F2388")]
pub fn subtract(out: &mut Vec2, a: &Vec2, b: &Vec2) {
    out.x = a.x - b.x;
    out.y = a.y - b.y;
}

/// Sets `out` to the vector perpendicular to `vec`, `(y, -x)`: `vec` turned
/// by 90 degrees clockwise when x points right and y up.
#[doc(alias = "func_800F23AC")]
pub fn set_perpendicular(out: &mut Vec2, vec: &Vec2) {
    out.x = vec.y;
    out.y = -vec.x;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cross_is_the_signed_area() {
        let x = Vec2::new(2.0, 0.0);
        let y = Vec2::new(0.0, 3.0);
        assert_eq!(cross(&x, &y), 6.0);
        assert_eq!(cross(&y, &x), -6.0);
        assert_eq!(cross(&x, &x), 0.0);
        assert_eq!(cross(&Vec2::new(1.0, 2.0), &Vec2::new(3.0, 4.0)), -2.0);
    }

    #[test]
    fn length_is_the_euclidean_length() {
        assert_eq!(length(&Vec2::new(3.0, 4.0)), 5.0);
        assert_eq!(length(&Vec2::new(-3.0, -4.0)), 5.0);
        assert_eq!(length(&Vec2::ZERO), 0.0);
    }

    #[test]
    fn the_octagon_is_exact_on_the_axes() {
        assert_eq!(octagon_length(&Vec2::new(5.0, 0.0)), 5.0);
        assert_eq!(octagon_length(&Vec2::new(0.0, -5.0)), 5.0);
        assert_eq!(octagon_length(&Vec2::new(-5.0, 0.0)), 5.0);
        // On a diagonal: 2 minus the factor (the true length is 1.4142).
        let diagonal = octagon_length(&Vec2::new(1.0, 1.0));
        assert!((diagonal - 1.585_786_4).abs() < 1e-6);
        // Never short of the true length, at most 15.9 percent over it.
        for degrees in 0..90 {
            let angle = (degrees as f32).to_radians();
            let vec = Vec2::new(angle.cos(), angle.sin());
            let approx = octagon_length(&vec);
            assert!((0.9999..=1.1590).contains(&approx), "{degrees}: {approx}");
        }
    }

    #[test]
    fn difference_and_perpendicular() {
        let mut out = Vec2::new(9.0, 9.0);
        subtract(&mut out, &Vec2::new(5.0, 7.0), &Vec2::new(1.0, 2.0));
        assert_eq!(out, Vec2::new(4.0, 5.0));
        set_perpendicular(&mut out, &Vec2::new(2.0, 3.0));
        assert_eq!(out, Vec2::new(3.0, -2.0));
        // The cross product of a vector with its perpendicular is minus its
        // squared length: 2 * -2 - 3 * 3.
        assert_eq!(cross(&Vec2::new(2.0, 3.0), &out), -13.0);
    }
}
