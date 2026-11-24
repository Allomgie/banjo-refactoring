//! The player's model (`PlayerModel`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/model.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::framework::markers::MarkerId;
use bt_core::math::matrix::Mat4;
use bt_core::math::vec3::Vec3;
use bt_render::camera::current::MatrixSlot;
use bt_render::model::settings::ModelPointsHandle;
use bt_render::model::vertex_instances::InstanceId;
use std::num::NonZeroU16;

/// T1. The model block (0x118 bytes). Offsets in the comments.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerModel {
    pub bone_matrices: Option<BoneMatricesId>, // +0x00 (s16) [O4]
    pub points: Option<ModelPointsHandle>,     // +0x04 [O4]
    pub skin_matrices: Option<MatrixSlot>,     // +0x08 [O4]
    /// +0x0C: the model asset's id; 0 none [O4: one test, `!= 0`; kept as the id, `set_model` compares it].
    pub model_id: i16,
    /// +0x0E: the tint (palette) asset's id; 0 none.
    pub tint_asset: i16,
    pub posed: bool, // +0x10 [O1: 0 and 1]
    /// +0x11 [O1: `set_draws_backpack` stores its argument's low byte].
    pub draws_backpack: u8,
    pub instance: Option<InstanceId>, // +0x12 (u8) [O4]
    /// +0x13: flips at every pose (two buffers) \[O1: XOR with 1 of a byte any writer may set\].
    pub buffer_flip: u8,
    pub alpha: u8,           // +0x14
    pub facing: ModelFacing, // +0x15 [O2]
    pub points_filled: bool, // +0x16 [O1]
    /// +0x17 \[O1: the setter stores its argument's low byte\].
    pub shown: u8,
    /// +0x18: drawn also in the player's own pane (the interface's `byte_18`) [O1: as `shown`].
    pub shown_in_own_view: u8,
    /// +0x19 \[O2: raw; 0 and 1 have a reaction in the draw\].
    pub view_mode: u8,
    /// +0x1A: the model was drawn in this frame (the interface's `byte_1a`) \[O1: 0 and 1\].
    pub drawn: bool,
    /// +0x1C: the model's scale (the interface's `float_1c`).
    pub scale: f32,
    pub pitch: f32,     // +0x20
    pub roll: f32,      // +0x24
    pub drawn_yaw: f32, // +0x28
    /// +0x2C: the point the model turns about; its height moves to `pivot_target_height`.
    pub pivot: Vec3,
    /// +0x38: x and z are never read [A: no reader but the init]; +0x3C is the target height.
    pub pivot_target: Vec3,
    /// +0x44: the offset the model is drawn at (the interface's `offset_44`).
    pub offset: Vec3,
    pub local_centre: Vec3,    // +0x50
    pub base_radius: f32,      // +0x5C
    pub base_draw_radius: f32, // +0x60
    pub centre: Vec3,          // +0x64
    pub radius: f32,           // +0x70
    pub draw_radius: f32,      // +0x74
    pub shadow: ShadowLink,    // +0x78 to +0x87
    /// +0x88 \[O1: the setter stores its argument's low byte\].
    pub tint_enabled: u8,
    pub tint: [u8; 4],             // +0x89 to +0x8C (r, g, b, a)
    pub secondary: SecondaryModel, // +0x90 to +0xC3
    /// +0xC4: the drawn yaw is overridden (the interface's `switch_c4`) \[O1: the setter stores its argument's low byte\].
    pub yaw_override_on: u8,
    /// +0xC8 (the interface's `float_c8`).
    pub yaw_override: f32,
    pub transform: Mat4,     // +0xCC
    pub detail: DetailModel, // +0x10C to +0x117
}

/// T-W1. The bone matrices of a marker or a shared animation (marker +0x10,
/// shared slot +0x00): the original's non-zero `s16` handle of
/// `func_800AE020`. One test for "none" (O4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BoneMatricesId(pub NonZeroU16);

/// T4. The detail model of model 0x607 (+0x10C to +0x117).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DetailModel {
    /// +0x10C: the detail model's asset id; 0 none \[O4\].
    pub model: i32,
    /// +0x110: the asset streamed in for the next detail; 0 none \[O4\].
    pub pending: i32,
    /// +0x114: the time until the next distance check.
    pub timer: f32,
}

/// T5. How the drawn yaw follows the player's (+0x15) \[O2: the setter stores any value\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelFacing(pub u8);
impl ModelFacing {
    pub const FORWARD: Self = Self(1);
    pub const BACKWARD: Self = Self(2);
    pub const FIXED: Self = Self(3);
}

/// T3. The second model (+0x90 to +0xC3; `LocalSub` and the two vectors).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SecondaryModel {
    pub bone_matrices: Option<BoneMatricesId>, // +0x90
    pub skin_matrices: Option<MatrixSlot>,     // +0x94
    pub scale: f32,                            // +0x98
    pub model_id: i16,                         // +0x9C
    pub tint_asset: i16,                       // +0x9E
    pub instance: Option<InstanceId>,          // +0xA0 (u8)
    pub posed: bool,                           // +0xA1
    pub draw_mode: DrawMode,                   // +0xA2 [O2]
    /// +0xA3 \[O1: the setter stores its argument's low byte\].
    pub shown: u8,
    /// +0xA4: the zone the model stands in; 0 none.
    pub zone: u8,
    pub zone_looked_up: bool, // +0xA5 [O1]
    pub zone_data: [i16; 3],  // +0xA6
    pub position: Vec3,       // +0xAC
    pub rotation: Vec3,       // +0xB8
}

/// T2. The shadow's part of the block (+0x78 to +0x87; `LocalAction`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowLink {
    pub scale: f32,          // +0x78
    pub scale_changed: bool, // +0x7C [O1]
    /// +0x80 \[O1: the setter stores its argument's low byte\].
    pub enabled: u8,
    pub enabled_changed: bool,    // +0x81 [O1]
    pub marker: Option<MarkerId>, // +0x84 [O4]
}

/// T6. Which models the draw draws (+0xA2) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawMode(pub u8);
impl DrawMode {
    pub const SINGLE: Self = Self(0);
    pub const DUAL: Self = Self(1);
    pub const FIRST_PERSON: Self = Self(2);
    pub const FIRST_PERSON_OPAQUE: Self = Self(3);
}

/// T8. The ROM tables of the unit (R-1.10; loaded at run time into
/// `Players::appearance`): the part-to-point table (`D_80117F00`), the
/// detail models (`D_80117DD0`), the detail models' maps (`D_80117DF0`),
/// `ba/preload`'s five tables.
#[derive(Clone, Debug, Default)]
pub struct ModelTables {
    pub part_points: Vec<PartPoint>,
    pub detail_models: Vec<DetailModelRow>,
    pub detail_maps: Vec<DetailMapRow>,
    pub form_models: Vec<FormModel>,
    pub multiplayer_models: [Vec<FormModelPair>; 4],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DetailModelRow {
    pub distance: f32,
    pub memory: i32,
    pub model: i32,
    pub dragon_model: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DetailMapRow {
    pub map: i16,
    pub row: i16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FormModel {
    pub model: i16,
    pub animation: i16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FormModelPair {
    pub model: i16,
    pub tint: i16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PartPoint {
    pub part: i16,
    pub point: i16,
}
