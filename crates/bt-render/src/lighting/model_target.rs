//! What the vertex lighting modes are given about the model they light.
//!
//! The model renderer calls a lighting mode with the render context of the
//! draw (`D_8012C948`, the `model` argument of the callbacks) and reads
//! the vertex block, the vertex normals and the packed vertices through it
//! (`func_800DF8B4`, `func_800DF8CC`, `func_800DF8BC`). The port's modes do not
//! follow the addresses: the caller (the draw part of `bt_render::model`)
//! resolves them and hands over the slices, and a [`LightingTarget`] says what
//! else the begin callbacks read from the model.
//!
//! # Provenance
//!
//! `func_800DF8D4` (`core2/1EB5E70.c`), the sphere that the four begin
//! callbacks (`core2/1EE7960.c`, `1EE8100.c`, `1EE8B70.c`,
//! `overlays/tr/angler.c`) compute from the vertex block's bounds, and the
//! packed vertex that the three modes read the base colour of.
//!
//! # Equivalence decisions
//!
//! - **`func_800DF8D4`** is called by the callbacks with no argument; its
//!   parameter register still holds the callback's `model` (category D). The
//!   function reads the words at `+0x20` and `+0x34` of it, which the render
//!   context holds as the bone matrices and the animation block. A context
//!   without bone matrices leaves `0` in the result register (the C has no
//!   `return` there): [`is_bone_transformed`] is false.
//!   (`bt_render::model::settings::has_zones_without_section_34` is the same
//!   test on a model asset, whose words at these offsets are other sections;
//!   the callbacks never pass one.)

use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::vec3::Vec3;

use crate::model::settings::RenderContext;

/// The address of a render context, which the lighting modes keep as their
/// `model` while they light a draw. The port never follows it: it says which
/// draw a state belongs to, as the word in the original does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContextHandle(pub u32);

/// What the begin callbacks of the lighting modes read of the model: the
/// render context, its handle (kept in the modes' state), and the bounding
/// sphere of the vertex block (`func_800B237C`), in the model's space.
#[derive(Debug, Clone, Copy)]
pub struct LightingTarget<'a> {
    /// The render context of the draw (the callbacks' `model`).
    pub context: &'a RenderContext,
    /// The address of the context, which the modes store as their model.
    pub handle: ContextHandle,
    /// The centre of the vertex block's bounds.
    pub center: Vec3,
    /// The radius of the vertex block's bounds.
    pub radius: f32,
}

/// Whether the draw has bone matrices and no animation block: then the
/// lights stay in world space and every geometry command transforms them.
/// The test of `func_800DF8D4`, which the callbacks call on their `model`
/// (see the module doc).
pub fn is_bone_transformed(context: &RenderContext) -> bool {
    context.bone_matrices.is_some() && context.anim_block.is_none()
}

impl LightingTarget<'_> {
    /// The bounding sphere of the model in the space of the matrix on top of
    /// the stack: the centre transformed, the radius times the draw's scale
    /// (the lines that open every begin callback).
    pub fn sphere_in_view(&self, stack: &MatrixStack) -> (Vec3, f32) {
        let mut transformed = Vec3::default();
        stack.transform_point(&mut transformed, &self.center);
        (transformed, self.radius * self.context.scale)
    }
}

/// The packed vertex of a model instance, as the lighting modes see it
/// (catalogue entry `PackedVertex`, 10 bytes): three `s16` that the
/// directional mode uses as its accumulator and no mode reads, and the base
/// colour, red, green, blue and one more byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PackedVertex {
    /// The three halfwords at `+0x00`: the position of the packed vertex,
    /// overwritten by the directional mode with its light sums.
    pub words: [i16; 3],
    /// The base colour at `+0x06` (red, green, blue) and the byte at `+0x09`.
    pub color: [u8; 4],
}

/// The bit of a vertex's flags that keeps the point-light modes from
/// colouring it.
pub const VERTEX_SKIPPED_FLAG: u16 = 0x1000;
