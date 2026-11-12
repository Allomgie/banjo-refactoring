//! The look-at of reflection mapping, as the model renderer builds it.
//!
//! Ported from `core1/1E2B7B0.c` (decomp `dd255b2`): `func_80013C80`, the
//! one function of that TU. It is libultra's `guLookAtReflect` under the
//! game's own name: it packs the eye, the point to look at and the up
//! direction into vectors, lets [`look_at_reflect`] build the float view
//! matrix and the two lights of the reflection ([`LookAtLights`]), and
//! converts the matrix to the RSP's fixed point with `guMtxF2L`
//! ([`FixedPointMatrix::from_floats`]).
//!
//! The mapping's open question asks whether this belongs to the camera.
//! It stays with the model renderer, whose draw entry is its only caller
//! (`func_800DE498`, for a model with the environment-mapping flag), and it
//! uses the camera's [`look_at_reflect`] for the maths.
//!
//! # Equivalence decisions
//!
//! - **The destination matrix.** The original writes the fixed-point matrix
//!   through a pointer into the frame's matrix buffer; the port returns it.
//!   The draw entry does not advance its matrix cursor after the call, so the
//!   next matrix of the frame is written over it: nothing of it reaches the
//!   display list.
//! - **The lights are an out-parameter**, because the original has stored
//!   them when the conversion of the matrix stops the game (an element of
//!   magnitude 32768 or more, which a translation reaches for a far eye);
//!   the matrix itself is returned and so is lost in that case (the adapter
//!   rebuilds the words the console has stored; see
//!   `port_tests::render_model_draw`).
//! - **The up direction** is copied into a local vector, as in the original:
//!   the camera's function replaces it with the camera's y axis, and the
//!   caller's vector stays as it was.

use bt_core::math::vec3::{self, Vec3};

use crate::camera::look_at::{LookAtLights, look_at_reflect};
use crate::gfx::matrix::FixedPointMatrix;
use bt_core::math::matrix::Mat4;

/// The fixed-point look-at matrix for a camera at `eye` that looks at `at`
/// with `up` above it, and the two lights of reflection mapping, which are
/// stored into `lights`.
///
/// # Panics
///
/// Where the console stops: if an element of the matrix has a magnitude of
/// 32768 or more ([`FixedPointMatrix::fixed`]), after `lights` is stored.
#[doc(alias = "func_80013C80")]
pub fn reflection_look_at(
    eye: &Vec3,
    at: &Vec3,
    up: &Vec3,
    lights: &mut LookAtLights,
) -> FixedPointMatrix {
    let mut matrix = Mat4::default();
    // The original takes the nine components as arguments and packs them
    // into vectors (`func_800EFA4C`); the up vector is a local one.
    let mut up_copy = Vec3::ZERO;
    vec3::set(&mut up_copy, up.x, up.y, up.z);
    *lights = look_at_reflect(&mut matrix, eye, at, &mut up_copy);
    FixedPointMatrix::from_floats(&matrix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looking_down_the_negative_z_axis_gives_the_identity_rotation() {
        let mut lights = LookAtLights::default();
        let matrix = reflection_look_at(
            &Vec3::new(0.0, 0.0, 5.0),
            &Vec3::ZERO,
            &Vec3::new(0.0, 1.0, 0.0),
            &mut lights,
        );
        assert_eq!(matrix.elements[0], [0x1_0000, 0, 0, 0]);
        assert_eq!(matrix.elements[1], [0, 0x1_0000, 0, 0]);
        assert_eq!(matrix.elements[2], [0, 0, 0x1_0000, 0]);
        assert_eq!(matrix.elements[3], [0, 0, -5 * 0x1_0000, 0x1_0000]);
        assert_eq!(lights.x_axis.direction, [127, 0, 0]);
        assert_eq!(lights.y_axis.direction, [0, 127, 0]);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn an_eye_beyond_the_fixed_point_range_stops() {
        let mut lights = LookAtLights::default();
        let _ = reflection_look_at(
            &Vec3::new(0.0, 0.0, 40000.0),
            &Vec3::ZERO,
            &Vec3::new(0.0, 1.0, 0.0),
            &mut lights,
        );
    }

    #[test]
    fn the_lights_are_stored_before_the_conversion_stops() {
        let mut lights = LookAtLights::default();
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            reflection_look_at(
                &Vec3::new(0.0, 0.0, 40000.0),
                &Vec3::ZERO,
                &Vec3::new(0.0, 1.0, 0.0),
                &mut lights,
            )
        }));
        assert!(stopped.is_err());
        assert_eq!(lights.x_axis.direction, [127, 0, 0]);
    }
}
