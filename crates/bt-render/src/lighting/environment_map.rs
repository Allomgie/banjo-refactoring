//! Environment-map (reflection) texture coordinates: the basis a model's
//! normals are projected onto.
//!
//! Ported from `core2/1EE8860.c` (decomp `dd255b2`): the begin and the end
//! callback, 2 of its 3 functions. `func_8010F070`, which writes the texture
//! coordinates, is not ported yet (see "Deferred").
//!
//! # What the original does
//!
//! A model with the environment-map flag has its texture coordinates
//! replaced by a function of the vertex normals, the "sphere map" look. The
//! begin callback (`func_8010EF70`) builds, once per draw, an orthonormal
//! basis relative to the viewer: the direction from the viewer to the model
//! (reversed to unit length), the right vector (the cross product of up and
//! that direction) and the up vector (the cross product of the direction and
//! the right vector). If the draw has no bone matrices (or has an animation
//! block) the right and up vectors are transformed by the inverse rotation of
//! the matrix on top of the stack, so they are in the space of the vertices.
//! The end callback (`func_8010F270`) forgets the model.
//!
//! # Deferred
//!
//! `func_8010F070` (the per-batch coordinates: `S = dot(right, n) * 992 +
//! 992`, `T` likewise with up) waits for three callees that are not ported:
//! the two loops `func_801164E0` and `func_8011649C` of the hand-written
//! `core2/1EEFCA0` (module `bt_render::model`) and the scratch pool
//! `func_80100480` of `core2/1EDCA30`. Listed in `deferred.toml`.
//!
//! # Rust shape
//!
//! [`EnvironmentMap`] is the state `D_80137210` to `D_80137238`.
//!
//! | Original | Rust |
//! |---|---|
//! | `D_80137210` | [`EnvironmentMap::model`] |
//! | `D_80137214` | [`EnvironmentMap::view_direction`] |
//! | `D_80137220` | [`EnvironmentMap::right`] |
//! | `D_8013722C` | [`EnvironmentMap::up`] |
//! | `D_80137238` | [`EnvironmentMap::bone_transformed`] |
//!
//! # Equivalence decisions
//!
//! - **`func_800DF8D4` is called without its argument** (category D, see
//!   [`super::model_target`]); the port passes the context.
//! - **The constant `0xBF800000`** that the C passes to the vector scaling
//!   is the bit pattern of -1.0 as an integer (the call has no prototype);
//!   the callee reads it as the float it is.
//! - **The viewer's position** is the callback's fourth argument, a pointer to
//!   three floats (`&D_8012CE98` at the call site); the port takes the
//!   vector.

use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::vec3::{Vec3, cross, normalize, set_length, subtract};

use super::model_target::{ContextHandle, is_bone_transformed};
use crate::model::settings::RenderContext;

/// The environment-map state of the draw in progress.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EnvironmentMap {
    /// The render context the mode was begun with; `None` after the end
    /// callback.
    pub model: Option<ContextHandle>,
    /// The direction from the model to the viewer, of length 1.
    pub view_direction: Vec3,
    /// The right vector of the basis.
    pub right: Vec3,
    /// The up vector of the basis.
    pub up: Vec3,
    /// Whether the draw has bone matrices and no animation block.
    pub bone_transformed: bool,
}

impl EnvironmentMap {
    /// A state of zeroed memory.
    pub fn new() -> EnvironmentMap {
        EnvironmentMap::default()
    }

    /// Builds the basis for a draw of the model whose context is given, as
    /// seen from `viewer` (`func_8010EF70`).
    #[doc(alias = "func_8010EF70")]
    pub fn begin(
        &mut self,
        stack: &MatrixStack,
        context: &RenderContext,
        handle: ContextHandle,
        viewer: &Vec3,
    ) {
        let bone_transformed = is_bone_transformed(context);
        let mut view_direction = Vec3::default();
        subtract(&mut view_direction, context.position(), viewer);
        set_length(&mut view_direction, -1.0);
        let world_up = Vec3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        };
        let mut right = Vec3::default();
        cross(&mut right, &world_up, &view_direction);
        normalize(&mut right);
        let mut up = Vec3::default();
        cross(&mut up, &view_direction, &right);
        normalize(&mut up);
        if !bone_transformed {
            up = in_vertex_space(stack, &up);
            right = in_vertex_space(stack, &right);
        }
        *self = EnvironmentMap {
            model: Some(handle),
            view_direction,
            right,
            up,
            bone_transformed,
        };
    }

    /// Forgets the model (`func_8010F270`).
    #[doc(alias = "func_8010F270")]
    pub fn end(&mut self) {
        self.model = None;
    }
}

/// A direction turned by the inverse rotation of the matrix on top of the
/// stack, into the space of the vertices.
fn in_vertex_space(stack: &MatrixStack, direction: &Vec3) -> Vec3 {
    let mut turned = Vec3::default();
    stack.transform_direction_column_vector(&mut turned, direction);
    turned
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::settings::BoneMatricesHandle;

    #[test]
    fn the_basis_for_a_viewer_in_front_is_the_axes() {
        let context = RenderContext {
            bone_matrices: Some(BoneMatricesHandle(1)),
            ..RenderContext::default()
        };
        let stack = MatrixStack::new();
        let mut env = EnvironmentMap::new();
        env.begin(
            &stack,
            &context,
            ContextHandle(0x1234),
            &Vec3 {
                x: 0.0,
                y: 0.0,
                z: 10.0,
            },
        );
        assert_eq!(env.model, Some(ContextHandle(0x1234)));
        assert!(env.bone_transformed);
        assert_eq!(
            env.view_direction,
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: 1.0
            }
        );
        assert_eq!(
            env.right,
            Vec3 {
                x: 1.0,
                y: 0.0,
                z: 0.0
            }
        );
        assert_eq!(
            env.up,
            Vec3 {
                x: 0.0,
                y: 1.0,
                z: 0.0
            }
        );
        env.end();
        assert_eq!(env.model, None);
    }
}
