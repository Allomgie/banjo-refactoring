//! The look-at matrix that also fills the two lights of reflection
//! mapping.
//!
//! Ported from `core2/1ECBCC0.c` (decomp `dd255b2`): `func_800F2984`, the
//! one function of that TU the mapping gives to the camera (the others are
//! `bt_core::math::matrix` and `bt_core::math::color`). Its one caller is
//! `func_80013C80` of `core1/1E2B7B0.c`, which converts the matrix to
//! fixed point: together they are libultra's `guLookAtReflect`.
//!
//! # What the original does
//!
//! From an eye point, a point to look at and an up vector it builds the
//! view matrix: the camera's x, y and z axis in the columns of the upper
//! left 3×3 part (row-vector convention), and the eye's position along
//! each axis, negated, in the last row. The camera looks down its negative
//! z axis. The up vector is replaced by the camera's y axis.
//!
//! The RSP computes the texture coordinates of reflection mapping from
//! two "lights" that hold the camera's x and y axis: each axis is scaled
//! by 128, capped at 127 and stored as three signed bytes. The lights'
//! colours are fixed: black for the first, (0, 128, 0) for the second.
//!
//! # Shape of the port
//!
//! The light structure of libultra (`LookAt`: two `Light` of 16 bytes,
//! each with its colour, a copy of the colour and the direction) is
//! [`LookAtLights`]. The copy of the colour and the padding are layout
//! of the RSP's structure and not kept: the platform writes them when it
//! hands the structure to its backend.
//!
//! # Equivalence decisions
//!
//! - **The colour copy.** The original writes each colour twice and four
//!   padding bytes as zero; [`LookAtLight`] holds the colour once.
//! - **Aliasing.** None: the cross products write to vectors that are not
//!   their sources.

use bt_core::math::color::Rgb8;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::matrix::{self, Mat4};
use bt_core::math::vec3::{self, Vec3};

/// The scale from an axis component to a light direction.
const DIRECTION_SCALE: f32 = 128.0;
/// The largest light direction component.
const DIRECTION_MAX: f32 = 127.0;

/// One light of the reflection look-at.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LookAtLight {
    /// The light's colour.
    pub color: Rgb8,
    /// The direction: a camera axis in 1/128, as signed bytes.
    pub direction: [i8; 3],
}

/// The two lights of reflection mapping (libultra's `LookAt`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LookAtLights {
    /// The light of the camera's x axis; black.
    pub x_axis: LookAtLight,
    /// The light of the camera's y axis; (0, 128, 0).
    pub y_axis: LookAtLight,
}

/// An axis component as a light direction: times 128, at most 127,
/// truncated, the low byte.
fn direction_component(component: f32) -> i8 {
    let scaled = if component * DIRECTION_SCALE < DIRECTION_MAX {
        component * DIRECTION_SCALE
    } else {
        DIRECTION_MAX
    };
    truncate_to_i32(scaled) as i8
}

fn direction(axis: &Vec3) -> [i8; 3] {
    [
        direction_component(axis.x),
        direction_component(axis.y),
        direction_component(axis.z),
    ]
}

/// Builds the view matrix of a camera at `eye` that looks at `at` into
/// `matrix`, and returns the two lights of reflection mapping. `up` is
/// replaced by the camera's y axis. The fourth column of the matrix is that
/// of the identity. The matrix stays an out-parameter: the original stores
/// it before the lights, whose conversions are where the console can stop.
///
/// Degenerate input is not an error: for `eye == at`, or an `up` along
/// the view direction, the axes that have no direction are zero vectors.
///
/// # Panics
///
/// If an axis component times 128 is below the `i32` range, which a
/// normalised axis cannot be: only where the lengths overflow a float
/// (inputs beyond about 1e19). The matrix and `up` are written then.
#[doc(alias = "func_800F2984")]
pub fn look_at_reflect(matrix: &mut Mat4, eye: &Vec3, at: &Vec3, up: &mut Vec3) -> LookAtLights {
    let mut z_axis = Vec3::ZERO;
    let mut x_axis = Vec3::ZERO;
    vec3::subtract(&mut z_axis, at, eye);
    vec3::set_length(&mut z_axis, -1.0);
    vec3::cross(&mut x_axis, up, &z_axis);
    vec3::normalize(&mut x_axis);
    vec3::cross(up, &z_axis, &x_axis);
    vec3::normalize(up);
    matrix::set_identity(matrix);
    for (column, axis) in [x_axis, *up, z_axis].iter().enumerate() {
        matrix.rows[0][column] = axis.x;
        matrix.rows[1][column] = axis.y;
        matrix.rows[2][column] = axis.z;
    }
    matrix.rows[3][0] = -vec3::dot(eye, &x_axis);
    matrix.rows[3][1] = -vec3::dot(eye, up);
    matrix.rows[3][2] = -vec3::dot(eye, &z_axis);
    LookAtLights {
        x_axis: LookAtLight {
            direction: direction(&x_axis),
            color: Rgb8::new(0, 0, 0),
        },
        y_axis: LookAtLight {
            direction: direction(up),
            color: Rgb8::new(0, 128, 0),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_direction_is_capped_at_127_and_keeps_its_sign() {
        assert_eq!(direction_component(1.0), 127);
        assert_eq!(direction_component(0.5), 64);
        assert_eq!(direction_component(-1.0), -128);
        assert_eq!(direction_component(-0.25), -32);
        assert_eq!(direction_component(0.0), 0);
        // Below -1 the byte wraps, as the original's `& 0xFF` does.
        assert_eq!(direction_component(-1.5), 64);
    }

    #[test]
    fn looking_down_the_negative_z_axis_is_the_identity_rotation() {
        let mut matrix = Mat4::default();
        let mut up = Vec3::new(0.0, 1.0, 0.0);
        let lights = look_at_reflect(&mut matrix, &Vec3::new(0.0, 0.0, 5.0), &Vec3::ZERO, &mut up);
        assert_eq!(matrix.rows[0], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(matrix.rows[1], [0.0, 1.0, 0.0, 0.0]);
        assert_eq!(matrix.rows[2], [0.0, 0.0, 1.0, 0.0]);
        assert_eq!(matrix.rows[3], [-0.0, -0.0, -5.0, 1.0]);
        assert_eq!(up, Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(lights.x_axis.direction, [127, 0, 0]);
        assert_eq!(lights.y_axis.direction, [0, 127, 0]);
        assert_eq!(lights.x_axis.color, Rgb8::new(0, 0, 0));
        assert_eq!(lights.y_axis.color, Rgb8::new(0, 128, 0));
    }
}
