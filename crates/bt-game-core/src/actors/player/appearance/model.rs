//! The player's model (`PlayerModel`, `core2/1E6B900.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/model.md` fills it in. Step K0-c ports the
//! level-0 readers and setters that work on the block alone (the player's word at +0x50 points
//! to it). The functions that reach the asset cache, the point buffer, the model render world or
//! the transformation need a whole player: step K0-G ports them ([`model_bone_overrides`]
//! `func_80092AD8`, [`secondary_model_asset`] `func_80093738`, [`reset_model_marks`]
//! `func_80093528`, [`multiplayer_form_model`] `func_80800000_bapreload`).
//!
//! Equivalence decisions:
//! - The readers return the field's own type: `drawn` is a `bool` (the block keeps 0 and 1, plan
//!   T1), the other bytes stay bytes (the original's callers compare them with literals).
//! - The vector readers (`func_80092B8C`, `func_80092D18`) copy into the caller's vector in the
//!   original; the port returns the vector (plan O6).
//! - `func_800932CC` compares its `int` argument with the stored byte before it narrows the
//!   argument to a byte; the port keeps that order.

use crate::actors::framework::components::BoneMatricesId as FrameworkBoneMatricesId;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{
    AssetRef, BoneOverridesRef, DeferredWorld, EngineWorld, ModelRenderWorld, ModelWorld,
    RecolourSource,
};
use crate::actors::player::appearance::backpack::{free_backpack, init_backpack};
use crate::actors::player::appearance::model_draw::{
    ModelDrawServices, ModelSlot, choose_detail_model, detail_model_asset, update_model_transform,
};
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::{Player, PlayerSlot, PlayersState, TransformationId};
use crate::session::SessionWorld;
use crate::subsystems::camera::{CameraState, player_control::player_pane};
use crate::world::manager::{LevelId, ManagerWorld, MapOptions};
use bt_assets::model::Section;
use bt_core::math::matrix::Mat4;
use bt_core::math::matrix::transform_point_row_vector;
use bt_core::math::scalar::abs_f32;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};
use bt_render::animation::AnimationEvaluator;
use bt_render::camera::current::MatrixSlot;
use bt_render::model::points::ModelPoints;
use bt_render::model::settings::ModelPointsHandle;
use bt_render::model::vertex_instances::InstanceId;
use std::num::NonZeroU16;

/// T1. The model block (0x118 bytes). Offsets in the comments.
#[derive(Clone, Debug, PartialEq, Default)]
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
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct DetailModel {
    /// +0x10C: the detail model's asset id; 0 none \[O4\].
    pub model: i32,
    /// +0x110: the asset streamed in for the next detail; 0 none \[O4\].
    pub pending: i32,
    /// +0x114: the time until the next distance check.
    pub timer: f32,
}

/// T5. How the drawn yaw follows the player's (+0x15) \[O2: the setter stores any value\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ModelFacing(pub u8);
impl ModelFacing {
    pub const FORWARD: Self = Self(1);
    pub const BACKWARD: Self = Self(2);
    pub const FIXED: Self = Self(3);
}

/// T3. The second model (+0x90 to +0xC3; `LocalSub` and the two vectors).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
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
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ShadowLink {
    pub scale: f32,          // +0x78
    pub scale_changed: bool, // +0x7C [O1]
    /// +0x80 \[O1: the setter stores its argument's low byte\].
    pub enabled: u8,
    pub enabled_changed: bool,    // +0x81 [O1]
    pub marker: Option<MarkerId>, // +0x84 [O4]
}

/// T6. Which models the draw draws (+0xA2) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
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

impl PlayerModel {
    /// Whether the model was drawn in this frame (`func_8009224C`).
    #[doc(alias = "func_8009224C")]
    #[doc(alias = "func_800F8874")]
    pub fn drawn(&self) -> bool {
        self.drawn
    }

    /// The model asset's id; 0 for none (`func_80092B80`).
    #[doc(alias = "func_80092B80")]
    pub fn model_id(&self) -> i16 {
        self.model_id
    }

    /// The centre of the model's bounds and its radius (`func_80092B8C`): the vector goes to the
    /// caller's vector in the original (plan O6: returned).
    #[doc(alias = "func_80092B8C")]
    #[doc(alias = "func_800F5BC4")]
    pub fn aim_offset(&self) -> (Vec3, f32) {
        (self.centre, self.radius)
    }

    /// Whether the drawn yaw is overridden (`func_80092BC4`): the byte as it is.
    #[doc(alias = "func_80092BC4")]
    pub fn yaw_override_on(&self) -> u8 {
        self.yaw_override_on
    }

    /// The yaw the model is drawn at (`func_80092BE8`).
    #[doc(alias = "func_80092BE8")]
    pub fn drawn_yaw(&self) -> f32 {
        self.drawn_yaw
    }

    /// The offset the model is drawn at (`func_80092D18`; plan O6: returned).
    #[doc(alias = "func_80092D18")]
    pub fn offset(&self) -> Vec3 {
        self.offset
    }

    /// Whether the model is shown (`func_80092EA4`): the byte as it is.
    #[doc(alias = "func_80092EA4")]
    pub fn shown(&self) -> u8 {
        self.shown
    }

    /// Whether the second model draws as `mode` (`func_80093DF4`).
    ///
    /// The original compares an `int` with the byte; the mode is the byte's type here.
    #[doc(alias = "func_80093DF4")]
    pub fn draw_mode_is(&self, mode: DrawMode) -> bool {
        self.secondary.draw_mode == mode
    }

    /// Sets whether the model draws the backpack (`func_8009272C`; the low byte of the argument).
    #[doc(alias = "func_8009272C")]
    pub fn set_draws_backpack(&mut self, value: i32) {
        self.draws_backpack = value as u8;
    }

    /// Forgets the shadow's marker (`func_80092AA4`): the marker is stopped elsewhere.
    #[doc(alias = "func_80092AA4")]
    pub fn forget_shadow(&mut self) {
        self.shadow.marker = None;
    }

    /// Sets the yaw the model is drawn at, brought into 0 to 360 (`func_8009328C`).
    ///
    /// # Panics
    ///
    /// As [`bt_core::math::trig::normalize_degrees`], for an angle of 7.7e11 degrees or more.
    #[doc(alias = "func_8009328C")]
    pub fn set_drawn_yaw(&mut self, yaw: f32) {
        self.drawn_yaw = normalize_degrees(yaw);
    }

    /// Sets the yaw the drawn yaw is overridden with (`func_800932BC`).
    #[doc(alias = "func_800932BC")]
    pub fn set_yaw_override(&mut self, yaw: f32) {
        self.yaw_override = yaw;
    }

    /// Switches the yaw override on or off (`func_800932CC`).
    ///
    /// A change restarts the override: switching it on resets its yaw to 0. The switch keeps the
    /// low byte of the argument; the change is judged on the whole argument against the stored
    /// byte, so an argument that differs only above the low byte is a change.
    #[doc(alias = "func_800932CC")]
    pub fn set_yaw_override_on(&mut self, on: i32) {
        if on != i32::from(self.yaw_override_on) {
            if on != 0 {
                self.yaw_override = 0.0;
            }
            self.yaw_override_on = on as u8;
        }
    }

    /// Sets whether the model is drawn in the player's own pane (`func_8009337C`; the low byte
    /// of the argument).
    #[doc(alias = "func_8009337C")]
    #[doc(alias = "func_800F817C")]
    pub fn set_shown_in_own_view(&mut self, shown: i32) {
        self.shown_in_own_view = shown as u8;
    }

    /// Forgets the matrices of the skin and of the second model's skin (`func_80093584`).
    #[doc(alias = "func_80093584")]
    pub fn clear_skin_matrices(&mut self) {
        self.secondary.skin_matrices = None;
        self.skin_matrices = None;
    }
}

impl PlayerModel {
    /// The view mode of the draw (`func_8009239C`): the byte as it is.
    #[doc(alias = "func_8009239C")]
    pub fn view_mode(&self) -> u8 {
        self.view_mode
    }

    /// Whether the model draws the backpack (`func_80092738`): the byte as it is.
    #[doc(alias = "func_80092738")]
    pub fn draws_backpack(&self) -> u8 {
        self.draws_backpack
    }

    /// The yaw the drawn yaw is overridden with (`func_80092BD0`).
    #[doc(alias = "func_80092BD0")]
    pub fn yaw_override(&self) -> f32 {
        self.yaw_override
    }

    /// The model's scale (`func_80092BDC`).
    #[doc(alias = "func_80092BDC")]
    #[doc(alias = "func_800F554C")]
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// The height of the point the model turns about (`func_80092BF4`).
    #[doc(alias = "func_80092BF4")]
    pub fn pivot_height(&self) -> f32 {
        self.pivot.y
    }

    /// How the drawn yaw follows the player's (`func_80092E50`).
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80092E50")]
    pub fn facing(&self) -> ModelFacing {
        self.facing
    }

    /// Whether the model is drawn in the player's own pane (`func_80092EB0`): the byte as it is.
    #[doc(alias = "func_80092EB0")]
    #[doc(alias = "func_800F6690")]
    pub fn shown_in_own_view(&self) -> u8 {
        self.shown_in_own_view
    }

    /// Whether the second model is shown (`func_800936F4`): the byte as it is.
    #[doc(alias = "func_800936F4")]
    pub fn secondary_shown(&self) -> u8 {
        self.secondary.shown
    }

    /// A point of the model's space in the world: the point times the model's transform
    /// (`func_80093504`; the original takes the result and the point as implicit arguments of
    /// the call it hands on, the port takes the point and returns the result).
    #[doc(alias = "func_80093504")]
    #[doc(alias = "func_800F51F0")]
    pub fn to_world(&self, point: &Vec3) -> Vec3 {
        let mut world_point = Vec3::ZERO;
        transform_point_row_vector(&mut world_point, &self.transform, point);
        world_point
    }

    /// Sets whether the model is tinted (`func_80092744`; the low byte of the argument).
    #[doc(alias = "func_80092744")]
    pub fn set_tint_enabled(&mut self, enabled: i32) {
        self.tint_enabled = enabled as u8;
    }

    /// Sets the tint, one byte of each of the four arguments (`func_80092750`).
    #[doc(alias = "func_80092750")]
    pub fn set_tint(&mut self, red: i32, green: i32, blue: i32, alpha: i32) {
        self.tint = [red as u8, green as u8, blue as u8, alpha as u8];
    }

    /// Sets the scale of the model's shadow and marks it changed (`func_80092864`).
    #[doc(alias = "func_80092864")]
    pub fn set_shadow_scale(&mut self, scale: f32) {
        self.shadow.scale = scale;
        self.shadow.scale_changed = true;
    }

    /// Switches the model's shadow on or off and marks the switch changed (`func_80092880`; the
    /// low byte of the argument).
    #[doc(alias = "func_80092880")]
    pub fn set_shadow_enabled(&mut self, enabled: i32) {
        self.shadow.enabled = enabled as u8;
        self.shadow.enabled_changed = true;
    }

    /// Sets the model's alpha (`func_80092EBC`; the low byte of the argument).
    #[doc(alias = "func_80092EBC")]
    pub fn set_alpha(&mut self, alpha: i32) {
        self.alpha = alpha as u8;
    }

    /// Sets the model's scale and, with it, its two radii and its centre (`func_80093230`). The
    /// radii are the base radii times the scale; the centre is scaled in place, so a second call
    /// scales the scaled centre again.
    #[doc(alias = "func_80093230")]
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
        self.radius = self.base_radius * scale;
        self.draw_radius = self.base_draw_radius * scale;
        vec3::scale_assign(&mut self.centre, scale);
    }

    /// Sets the height of the point the model turns about, and its target height with it
    /// (`func_80093300`).
    #[doc(alias = "func_80093300")]
    pub fn set_pivot_height(&mut self, height: f32) {
        self.pivot.y = height;
        self.set_pivot_target_height(height);
    }

    /// Sets the height the pivot moves to (`func_8009332C`).
    #[doc(alias = "func_8009332C")]
    pub fn set_pivot_target_height(&mut self, height: f32) {
        self.pivot_target.y = height;
    }

    /// Sets the offset the model is drawn at (`func_8009333C`; the original copies the vector
    /// its caller's argument registers hold).
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_8009333C")]
    pub fn set_offset(&mut self, offset: &Vec3) {
        vec3::copy(&mut self.offset, offset);
    }

    /// Sets the height of the offset the model is drawn at (`func_80093360`).
    #[doc(alias = "func_80093360")]
    pub fn set_offset_height(&mut self, height: f32) {
        self.offset.y = height;
    }

    /// Sets whether the model is shown (`func_80093370`; the low byte of the argument).
    #[doc(alias = "func_80093370")]
    #[doc(alias = "func_800F8150")]
    pub fn set_shown(&mut self, shown: i32) {
        self.shown = shown as u8;
    }

    /// Moves the pivot's height one step toward its target (`func_80093388`): onto the target
    /// when it is less than 0.01 away, else by the distance when that is at most 5 and by 1
    /// beyond.
    #[doc(alias = "func_80093388")]
    pub fn step_pivot(&mut self) {
        let remaining = self.pivot_target.y - self.pivot.y;
        let distance = abs_f32(remaining);
        if distance < PIVOT_REACHED {
            self.pivot.y = self.pivot_target.y;
            return;
        }
        let step = if PIVOT_STEP_LIMIT < distance {
            1.0
        } else {
            distance
        };
        if 0.0 < remaining {
            self.pivot.y += step;
        } else {
            self.pivot.y -= step;
        }
    }

    /// Sets which models the draw draws (`func_800936CC`; the low byte of the argument).
    #[doc(alias = "func_800936CC")]
    pub fn set_draw_mode(&mut self, mode: i32) {
        self.secondary.draw_mode = DrawMode(mode as u8);
    }

    /// Sets the second model's scale (`func_800936D8`).
    #[doc(alias = "func_800936D8")]
    pub fn set_secondary_scale(&mut self, scale: f32) {
        self.secondary.scale = scale;
    }

    /// Sets whether the second model is shown (`func_800936E8`; the low byte of the argument).
    #[doc(alias = "func_800936E8")]
    pub fn set_secondary_shown(&mut self, shown: i32) {
        self.secondary.shown = shown as u8;
    }

    /// Sets the view mode of the draw (`func_80093700`; the low byte of the argument).
    #[doc(alias = "func_80093700")]
    pub fn set_view_mode(&mut self, mode: i32) {
        self.view_mode = mode as u8;
    }

    /// Puts the model's centre where its centre in the model's space is in the world
    /// (`func_800920C8`).
    #[doc(alias = "func_800920C8")]
    pub fn update_centre(&mut self) {
        self.centre = self.to_world(&self.local_centre);
    }
}

/// The distance under which the pivot's height is at its target (`D_80124D40`).
const PIVOT_REACHED: f32 = 0.01;

/// The distance above which the pivot's height moves by 1 only (the original's literal).
const PIVOT_STEP_LIMIT: f32 = 5.0;

/// The point buffers of the player's models, cleared in place (`func_800DBEB0`).
///
/// D-4b-5 (step K0-G): [`EngineWorld`] gives a
/// point buffer to read, to add and to take back, none to change in place; the frame's reset
/// clears the buffer without giving up its handle. Required with the world of step 4d.
pub trait ModelPointsWorld {
    /// Sets every point of the buffer to the origin (`ModelPoints::clear`).
    fn clear_model_points(&mut self, points: ModelPointsHandle);
}

/// The list of bone overrides of the player's model, `None` when the model has none
/// (`func_80092AD8`: the bone matrices' block of the model's handle, then its list).
#[doc(alias = "func_80092AD8")]
pub fn model_bone_overrides<W: PlayersState + ModelRenderWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> Option<BoneOverridesRef> {
    let matrices = world
        .player(player)
        .model
        .bone_matrices
        .map(|id| FrameworkBoneMatricesId(id.0));
    world.bone_overrides(matrices)
}

/// The asset of the player's model, loaded on a miss; its use ends at once unless the caller keeps
/// it in use (`func_80092B04`; the detail model's asset for the model 0x607). The original's
/// flag is an `int` and only 0 ends the use.
#[doc(alias = "func_80092B04")]
pub fn model_asset<W: PlayersState + ModelWorld>(
    world: &mut W,
    player: PlayerSlot,
    keep_in_use: bool,
) -> Option<AssetRef> {
    let id = world.player(player).model.model_id;
    if id == 0x607 {
        return detail_model_asset(world, player, keep_in_use);
    }
    let asset = world.cached_asset(id as u16);
    if !keep_in_use {
        world.end_asset_use(id as u16);
    }
    asset
}

impl<W: AnimationEvaluator> Player<W> {
    /// Chooses how the drawn yaw follows the player's (`func_800931AC`): a change to or from the
    /// backward facing turns the player by 180 degrees at once. The facing keeps its low byte.
    #[doc(alias = "func_800931AC")]
    pub fn set_model_facing(&mut self, facing: i32) {
        let current = self.model.facing;
        if facing != i32::from(current.0)
            && (facing == i32::from(ModelFacing::BACKWARD.0) || current == ModelFacing::BACKWARD)
        {
            self.yaw
                .set_ideal(normalize_degrees(self.yaw.get() + 180.0));
            self.yaw.apply_ideal();
        }
        self.model.facing = ModelFacing(facing as u8);
    }
}

/// The model and the tint of a transformation (`bapreload_entrypoint_0`): in multiplayer those of
/// [`multiplayer_form_model`]; else the Kazooie's 0x83A for a dragon and 0x61C otherwise
/// (the form 11), or the form's row of the table, whose empty model is 0 in the level 13 and 0x607
/// elsewhere; the tint is 0.
///
/// # Panics
///
/// "form_model: the form {form} is beside the table" for a form the table has no row for (glitch
/// candidate: the original reads beside the table; the callers pass the 20 forms).
#[doc(alias = "bapreload_entrypoint_0")]
#[doc(alias = "_bapreload_entrypoint_0")]
pub fn form_model<W: PlayersState + ManagerWorld + CameraState + SessionWorld + LifecycleWorld>(
    world: &mut W,
    player: PlayerSlot,
    form: i32,
) -> (i16, i16) {
    if world.in_multiplayer() {
        return multiplayer_form_model(world, player, form);
    }
    if form == i32::from(TransformationId::KAZOOIE.0) {
        let model = if world.is_dragon_kazooie() {
            0x83A
        } else {
            0x61C
        };
        return (model, 0);
    }
    let row = usize::try_from(form)
        .ok()
        .and_then(|form| world.players().appearance.models.form_models.get(form))
        .unwrap_or_else(|| panic!("form_model: the form {form} is beside the table"));
    let model = row.model;
    if model != 0 {
        return (model, 0);
    }
    (
        if world.current_level() == LevelId(13) {
            0
        } else {
            0x607
        },
        0,
    )
}

/// The asset of the second model (`func_80093738`; the id is kept as an asset id, 0 to 0xFFFF).
///
/// \[D\] The original has no `return`: the asset cache's result stays in the result register
/// and the callers read it there; the port returns it.
#[doc(alias = "func_80093738")]
pub fn secondary_model_asset<W: PlayersState + ModelWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> Option<AssetRef> {
    let id = world.player(player).model.secondary.model_id;
    world.cached_asset(id as u16)
}

/// Starts a frame: the model is not drawn, its points are cleared and not filled, the second
/// model's zone is not looked up and neither model is posed (`func_80093528`).
///
/// # Panics
///
/// "reset_model_marks: the model has no point buffer" for a model without one (the original
/// clears through the NULL pointer; row of the DEVIATIONS file).
#[doc(alias = "func_80093528")]
pub fn reset_model_marks<W: PlayersState + ModelPointsWorld>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).model.drawn = false;
    let points = world
        .player(player)
        .model
        .points
        .expect("reset_model_marks: the model has no point buffer");
    world.clear_model_points(points);
    let model = &mut world.player_mut(player).model;
    model.points_filled = false;
    model.secondary.zone_looked_up = false;
    model.secondary.posed = false;
    model.posed = false;
}

/// The model and the tint of a transformation in multiplayer: the pair the form's table gives
/// the player's pane (the player's slot outside a split-screen map), for the transformations the
/// table covers; the plain model 0x607 for any other, the Clockwork Kazooie's 0x60E for its form
/// (`func_80800000_bapreload`). The tables of [`ModelTables::multiplayer_models`] are in the order
/// Banjo-Kazooie, Kazooie, Bee, Submarine (the original's addresses `D_808002F0` to
/// `D_80800320`).
///
/// # Panics
///
/// "multiplayer_form_model: the pane {pane} is beside the table" for a pane the table does not
/// have (glitch candidate: the original reads beside the table; the rows are four).
#[doc(alias = "func_80800000_bapreload")]
pub fn multiplayer_form_model<W: PlayersState + ManagerWorld + CameraState>(
    world: &mut W,
    player: PlayerSlot,
    form: i32,
) -> (i16, i16) {
    let table = match u8::try_from(form).map(TransformationId) {
        Ok(TransformationId::BANJO_KAZOOIE) => 0,
        Ok(TransformationId::KAZOOIE) => 1,
        Ok(TransformationId::BEE) => 2,
        Ok(TransformationId::SUBMARINE) => 3,
        Ok(TransformationId::CLOCKWORK_KAZOOIE) => return (0x60E, 0),
        _ => return (0x607, 0),
    };
    let row = if world.map_has(MapOptions::SPLIT_SCREEN) {
        player_pane(world, player)
    } else {
        player.0
    };
    let pair = usize::try_from(row)
        .ok()
        .and_then(|row| world.players().appearance.models.multiplayer_models[table].get(row))
        .unwrap_or_else(|| panic!("multiplayer_form_model: the pane {row} is beside the table"));
    (pair.model, pair.tint)
}

/// One of the numbered places of the model's body (`func_800921E0`'s `part`): 1 to 10, the
/// callers' literals (plan O5). The number is the row of the part-to-point table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BodyPart(pub i32);

/// What the model's functions ask of the rest of the game, on top of the worlds the player's
/// other modules name: the shadow's actor (`effects::shadow`, `framework::spawn`). One method
/// per original callee (D-4b-5).
pub trait ModelShadowServices {
    /// `func_80108474` (`framework::spawn::spawn_at_point`) with yaw 0, and the marker of the
    /// actor it makes: the shadow's actor, `None` where the spawn gives none.
    fn spawn_shadow_marker(&mut self, actor: u32, position: &Vec3) -> Option<MarkerId>;
    /// `func_800A70D0` (`effects::shadow::set_shadow_owner`). The player the shadow follows.
    fn set_shadow_owner(&mut self, marker: MarkerId, owner: i32);
    /// `func_800A70B0` (`effects::shadow::despawn_shadow`). Ends the shadow of a marker.
    fn despawn_shadow(&mut self, marker: MarkerId);
}

/// The worlds the model's lifecycle, assets and instances need.
pub trait ModelBounds:
    PlayersState
    + EngineWorld
    + ModelWorld
    + ModelRenderWorld
    + ManagerWorld
    + CameraState
    + SessionWorld
    + LifecycleWorld
{
}

impl<
    W: PlayersState
        + EngineWorld
        + ModelWorld
        + ModelRenderWorld
        + ManagerWorld
        + CameraState
        + SessionWorld
        + LifecycleWorld,
> ModelBounds for W
{
}

/// The point of the model's body the point buffer holds for a part (`func_800921E0`, its ten
/// wrappers `func_80092C00`, `func_80092C24`, `func_80092C48`, `func_80092C6C`, `func_80092D9C`,
/// `func_80092DC0`, `func_80092DE4`, `func_80092E08`, `func_80092E2C`, `func_80092E5C` with the
/// parts 1, 2, 7, 6, 3, 4, 8, 9, 10, 5): the player's position while the point is the origin
/// (not filled yet).
///
/// # Panics
///
/// As [`part_point`].
#[doc(alias = "func_800921E0")]
#[doc(alias = "func_80092C00")]
#[doc(alias = "func_80092C24")]
#[doc(alias = "func_80092C48")]
#[doc(alias = "func_80092C6C")]
#[doc(alias = "func_80092D9C")]
#[doc(alias = "func_80092DC0")]
#[doc(alias = "func_80092DE4")]
#[doc(alias = "func_80092E08")]
#[doc(alias = "func_80092E2C")]
#[doc(alias = "func_80092E5C")]
pub fn model_point<W: PlayersState + EngineWorld>(
    world: &mut W,
    player: PlayerSlot,
    part: BodyPart,
) -> Vec3 {
    let point = part_point(world, player, part);
    or_position(world, player, point)
}

/// The point of the buffer for a part, whether or not it is the origin: the table's look-up
/// (`func_8009C2A0`).
///
/// # Panics
///
/// "model_point: the model has no point buffer" (the original reads through NULL) and
/// "model_point: the part {part} is beside the table" (the original reads beside
/// `D_80117F00`): glitch candidates; the callers pass 1 to 10.
#[doc(alias = "func_8009C2A0")]
pub fn part_point<W: PlayersState + EngineWorld>(
    world: &mut W,
    player: PlayerSlot,
    part: BodyPart,
) -> Vec3 {
    let index = usize::try_from(part.0)
        .ok()
        .and_then(|row| world.players().appearance.models.part_points.get(row))
        .unwrap_or_else(|| panic!("model_point: the part {} is beside the table", part.0))
        .point;
    buffer_point(world, player, i32::from(index), "model_point")
}

/// The point, or the player's position where the point is the origin.
fn or_position<W: PlayersState>(world: &mut W, player: PlayerSlot, point: Vec3) -> Vec3 {
    if vec3::is_zero(&point) {
        world.player(player).position.get()
    } else {
        point
    }
}

fn buffer_point<W: PlayersState + EngineWorld>(
    world: &mut W,
    player: PlayerSlot,
    index: i32,
    who: &str,
) -> Vec3 {
    let points = world
        .player(player)
        .model
        .points
        .unwrap_or_else(|| panic!("{who}: the model has no point buffer"));
    world.model_points(points).get(index)
}

/// The point of the buffer at a number, or the player's position where it is the origin
/// (`func_80092C90`; the original gets the point through its out-parameter).
///
/// # Panics
///
/// "model_point: the model has no point buffer", and as [`ModelPoints::get`] for a number that
/// is not a place of the buffer.
#[doc(alias = "func_80092C90")]
pub fn model_point_by_number<W: PlayersState + EngineWorld>(
    world: &mut W,
    player: PlayerSlot,
    point: i32,
) -> Vec3 {
    let found = buffer_point(world, player, point, "model_point");
    or_position(world, player, found)
}

/// The position of a body point of the buffer, and whether it is not the origin
/// (`func_80092CDC`: no fall-back to the player's position).
///
/// # Panics
///
/// "bone_position: the model has no point buffer", and as [`ModelPoints::get`].
#[doc(alias = "func_80092CDC")]
pub fn bone_position<W: PlayersState + EngineWorld>(
    world: &mut W,
    player: PlayerSlot,
    point: i32,
) -> (Vec3, bool) {
    let found = buffer_point(world, player, point, "bone_position");
    let known = vec3::is_nonzero(&found);
    (found, known)
}

/// The point half way between the model's parts 4 and 3 (`func_80092D44`).
///
/// # Panics
///
/// As [`model_point`].
#[doc(alias = "func_80092D44")]
pub fn model_mid_point<W: PlayersState + EngineWorld>(world: &mut W, player: PlayerSlot) -> Vec3 {
    let first = model_point(world, player, BodyPart(4));
    let second = model_point(world, player, BodyPart(3));
    let mut mid = Vec3::ZERO;
    vec3::add(&mut mid, &first, &second);
    vec3::scale_assign(&mut mid, 0.5);
    mid
}

/// The list of the model's bone matrices, as the original's look-up hands it out
/// (`func_80092E80`; \[D\] the original has no `return`: the look-up's result stays in the result
/// register and the callers read it there; the port returns it).
#[doc(alias = "func_80092E80")]
pub fn model_bone_matrices<W: PlayersState + ModelDrawServices>(
    world: &mut W,
    player: PlayerSlot,
) -> u32 {
    let matrices = world
        .player(player)
        .model
        .bone_matrices
        .map(|id| FrameworkBoneMatricesId(id.0));
    world.bone_matrices_handle(matrices)
}

/// The list of bone overrides of the second model, `None` when it has none (`func_8009370C`).
#[doc(alias = "func_8009370C")]
pub fn secondary_bone_overrides<W: PlayersState + ModelRenderWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> Option<BoneOverridesRef> {
    let matrices = world
        .player(player)
        .model
        .secondary
        .bone_matrices
        .map(|id| FrameworkBoneMatricesId(id.0));
    world.bone_overrides(matrices)
}

/// Resets the player's model's bone overrides (`func_80092AB0`).
///
/// # Panics
///
/// "reset_model_bone_overrides: the model has no bone overrides" where the original resets
/// through NULL (glitch candidate).
#[doc(alias = "func_80092AB0")]
pub fn reset_model_bone_overrides<W: PlayersState + ModelRenderWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    let overrides = model_bone_overrides(world, player)
        .expect("reset_model_bone_overrides: the model has no bone overrides");
    world.reset_bone_overrides(overrides);
}

/// Puts the model and the tint of the player's transformation on the player (`func_80092778`).
///
/// # Panics
///
/// As [`form_model`], [`set_model`] and [`set_tint_asset`].
#[doc(alias = "func_80092778")]
pub fn reload_model<W: ModelBounds>(world: &mut W, player: PlayerSlot) {
    let form = i32::from(world.player(player).common.transformation().0);
    let (model, tint) = form_model(world, player, form);
    set_model(world, player, i32::from(model));
    set_tint_asset(world, player, i32::from(tint) as u32);
}

/// The model's instance or the second model's.
fn instance_of(model: &mut PlayerModel, slot: ModelSlot) -> &mut Option<InstanceId> {
    match slot {
        ModelSlot::Primary => &mut model.instance,
        ModelSlot::Secondary => &mut model.secondary.instance,
    }
}

/// Makes the vertex instance of a model again, tinted by the tint asset (`func_80093070`): the
/// old instance is released, the new one is made for the model and its vertices take the
/// tint's colours.
///
/// # Panics
///
/// "replace_tinted_instance: the model is not in the cache" and "... the tint is not in the
/// cache" where the original reads through a missing asset (glitch candidates).
#[doc(alias = "func_80093070")]
fn replace_tinted_instance<W: ModelBounds>(
    world: &mut W,
    player: PlayerSlot,
    tint_asset: i32,
    model_id: i16,
    slot: ModelSlot,
) {
    let asset = world.cached_asset(model_id as u16);
    let tint = world.cached_asset(tint_asset as u16);
    let with_variant = world.player(player).light_query.active_flag() != 0;
    if let Some(old) = instance_of(&mut world.player_mut(player).model, slot).take() {
        world.release_vertex_instance(old);
    }
    let created = world.create_vertex_instance(asset, model_id as u16, 1, with_variant, 0, None);
    *instance_of(&mut world.player_mut(player).model, slot) = created;
    let asset = asset.expect("replace_tinted_instance: the model is not in the cache");
    let vertices = world.model_vertices(asset);
    let buffer = world.instance_buffer(created, 0);
    let tint = tint.expect("replace_tinted_instance: the tint is not in the cache");
    world.recolour_vertices(buffer, vertices, RecolourSource::Asset(tint));
}

/// Sets the tint asset of the player's model and tints its instance again (`func_8009312C`):
/// nothing for no tint and for the tint it has.
///
/// # Panics
///
/// As the instance's replacement.
#[doc(alias = "func_8009312C")]
pub fn set_tint_asset<W: ModelBounds>(world: &mut W, player: PlayerSlot, tint: u32) {
    if tint == 0 {
        return;
    }
    let model = &mut world.player_mut(player).model;
    if tint == i32::from(model.tint_asset) as u32 {
        return;
    }
    model.tint_asset = tint as i16;
    let model_id = model.model_id;
    replace_tinted_instance(world, player, tint as i32, model_id, ModelSlot::Primary);
}

/// Sets the tint asset of the second model and tints its instance again (`func_8009316C`).
///
/// # Panics
///
/// As [`set_tint_asset`].
#[doc(alias = "func_8009316C")]
pub fn set_secondary_tint_asset<W: ModelBounds>(world: &mut W, player: PlayerSlot, tint: i32) {
    if tint == 0 {
        return;
    }
    let secondary = &mut world.player_mut(player).model.secondary;
    if tint == i32::from(secondary.tint_asset) {
        return;
    }
    secondary.tint_asset = tint as i16;
    let model_id = secondary.model_id;
    replace_tinted_instance(world, player, tint, model_id, ModelSlot::Secondary);
}

/// Changes the model of the player (`func_80092EC8`): the old model's asset, instance and
/// tint are let go, the detail model is chosen for the new one, and for a new model the asset is
/// held, the bone matrices follow its skeleton, the instance is made and the model's bounds and
/// radii are taken from its vertices. Nothing for the model the player has.
///
/// # Panics
///
/// "set_model: the model is not in the cache", "set_model: the model has no skeleton" and
/// "set_model: the model has no bone matrices" where the original reads through NULL (glitch
/// candidates), and as [`choose_detail_model`].
#[doc(alias = "func_80092EC8")]
pub fn set_model<W: ModelBounds>(world: &mut W, player: PlayerSlot, model_id: i32) {
    let current = world.player(player).model.model_id;
    if model_id == i32::from(current) {
        return;
    }
    if current != 0 {
        world.hold_asset(current as u16, false);
        world.free_asset(current as u16);
        world.player_mut(player).model.tint_asset = 0;
    }
    if let Some(instance) = world.player_mut(player).model.instance.take() {
        world.release_vertex_instance(instance);
    }
    world.player_mut(player).model.model_id = model_id as i16;
    choose_detail_model(world, player, model_id as u32);
    if model_id == 0 {
        return;
    }
    let asset = model_asset(world, player, false);
    let model_id = world.player(player).model.model_id;
    world.hold_asset(model_id as u16, true);
    let asset = asset.expect("set_model: the model is not in the cache");
    let skeleton = world
        .model_section(asset, Section::Skeleton)
        .expect("set_model: the model has no skeleton");
    let matrices = world
        .player(player)
        .model
        .bone_matrices
        .expect("set_model: the model has no bone matrices");
    world.resize_bone_matrices(FrameworkBoneMatricesId(matrices.0), skeleton);
    if world.player(player).model.instance.is_none() {
        let copies = i32::from(world.model_section(asset, Section::AtOffset28).is_some());
        let with_variant = world.player(player).light_query.active_flag() != 0;
        let instance = world.create_vertex_instance(
            Some(asset),
            model_id as u16,
            copies,
            with_variant,
            0,
            None,
        );
        world.player_mut(player).model.instance = instance;
    }
    let vertices = world.model_vertices(asset);
    let (centre, radius) = world.vertex_centre_and_radius(vertices);
    let model = &mut world.player_mut(player).model;
    model.local_centre = centre;
    model.base_radius = radius;
    model.local_centre.z = 0.0;
    model.local_centre.x = model.local_centre.z;
    model.centre = model.local_centre;
    model.radius = model.base_radius;
    let vertices = world.model_vertices(asset);
    let draw_radius = f32::from(world.vertex_radii(vertices).1);
    let model = &mut world.player_mut(player).model;
    model.draw_radius = draw_radius;
    model.base_draw_radius = draw_radius;
}

/// Changes the second model of the player (`func_8009359C`): the old one's instance, bone
/// matrices, asset and tint are let go (and for no model the draw mode is the single one); a new
/// one gets its asset held, its instance and its bone matrices with a list of 12 bone overrides.
/// Nothing for the model it has.
///
/// # Panics
///
/// "set_secondary_model: the model is not in the cache" and "... has no bone matrices" where the
/// original reads through NULL (glitch candidates).
#[doc(alias = "func_8009359C")]
pub fn set_secondary_model<W: ModelBounds>(world: &mut W, player: PlayerSlot, model_id: i32) {
    let secondary = &mut world.player_mut(player).model.secondary;
    let current = secondary.model_id;
    if model_id == i32::from(current) {
        return;
    }
    if current != 0 {
        let released = secondary.instance.take();
        let matrices = secondary.bone_matrices.take();
        if let Some(instance) = released {
            world.release_vertex_instance(instance);
        }
        let matrices =
            matrices.expect("set_secondary_model: the second model has no bone matrices");
        world.free_bone_matrices(FrameworkBoneMatricesId(matrices.0));
        world.hold_asset(current as u16, false);
        world.free_asset(current as u16);
        let secondary = &mut world.player_mut(player).model.secondary;
        secondary.model_id = 0;
        secondary.tint_asset = 0;
    }
    if model_id == 0 {
        world.player_mut(player).model.secondary.draw_mode = DrawMode::SINGLE;
        return;
    }
    world.player_mut(player).model.secondary.model_id = model_id as i16;
    let asset = secondary_model_asset(world, player);
    world.hold_asset(model_id as u16, true);
    let asset = asset.expect("set_secondary_model: the model is not in the cache");
    let copies = i32::from(world.model_section(asset, Section::AtOffset28).is_some());
    let with_variant = world.player(player).light_query.active_flag() != 0;
    let instance =
        world.create_vertex_instance(Some(asset), model_id as u16, copies, with_variant, 0, None);
    let matrices = world.new_bone_matrices();
    let secondary = &mut world.player_mut(player).model.secondary;
    secondary.instance = instance;
    secondary.bone_matrices = matrices.map(|id| BoneMatricesId(id.0));
    let matrices = matrices.expect("set_secondary_model: no bone matrices were made");
    world.new_bone_overrides(matrices, 12);
}

/// Starts the player's model (`func_80092898`): the backpack, the fields, a block of bone
/// matrices with a list of 10 bone overrides and a point buffer; the model shown, in its own
/// view, at scale 1, facing forward, with the model and tint of the player's form, and the
/// shadow at scale 1.
///
/// # Panics
///
/// As [`reload_model`] and [`set_model`], and "init_model: no bone matrices were made".
#[doc(alias = "func_80092898")]
pub fn init_model<W: ModelBounds>(world: &mut W, player: PlayerSlot) {
    init_backpack(world, player);
    let model = &mut world.player_mut(player).model;
    model.draws_backpack = 0;
    model.alpha = 0xFF;
    model.posed = false;
    model.points_filled = false;
    model.instance = None;
    model.buffer_flip = 0;
    model.model_id = 0;
    model.secondary.draw_mode = DrawMode::SINGLE;
    model.set_secondary_shown(0);
    model.secondary.model_id = 0;
    model.set_view_mode(1);
    let matrices = world.new_bone_matrices();
    world.player_mut(player).model.bone_matrices = matrices.map(|id| BoneMatricesId(id.0));
    let matrices = matrices.expect("init_model: no bone matrices were made");
    world.new_bone_overrides(matrices, 10);
    world.player_mut(player).model.tint_enabled = 0;
    let points = world.add_model_points(ModelPoints::new());
    let model = &mut world.player_mut(player).model;
    model.points = Some(points);
    model.shadow.marker = None;
    model.shadow.scale_changed = false;
    model.shadow.enabled_changed = false;
    vec3::clear(&mut model.pivot);
    vec3::clear(&mut model.pivot_target);
    vec3::clear(&mut model.offset);
    model.pitch = 0.0;
    model.roll = model.pitch;
    model.drawn_yaw = model.pitch;
    model.set_shown(1);
    model.set_shown_in_own_view(1);
    model.set_scale(1.0);
    model.facing = ModelFacing(0);
    world.player_mut(player).set_model_facing(1);
    reload_model(world, player);
    world.player_mut(player).model.set_shadow_scale(1.0);
}

/// Ends the player's model (`func_80092A1C`): no model, no second model, the bone matrices and
/// the point buffer given back, the shadow's marker ended, the backpack freed.
///
/// # Panics
///
/// "free_model: the model has no bone matrices" and "free_model: the model has no point buffer"
/// where the original frees through NULL (glitch candidates), and as [`set_model`].
#[doc(alias = "func_80092A1C")]
pub fn free_model<W: ModelBounds + ModelShadowServices>(world: &mut W, player: PlayerSlot) {
    set_model(world, player, 0);
    set_secondary_model(world, player, 0);
    let matrices = world
        .player_mut(player)
        .model
        .bone_matrices
        .take()
        .expect("free_model: the model has no bone matrices");
    world.free_bone_matrices(FrameworkBoneMatricesId(matrices.0));
    let points = world
        .player_mut(player)
        .model
        .points
        .take()
        .expect("free_model: the model has no point buffer");
    world.remove_model_points(points).free();
    if let Some(marker) = world.player_mut(player).model.shadow.marker.take() {
        world.despawn_shadow(marker);
    }
    free_backpack(world, player);
}

/// The words of the deferred spawn of the player's shadow: the shadow actor's id.
const SHADOW_ACTOR: u32 = 0x215;

/// Updates the player's model in a frame (`func_80093448`): a player without a shadow gets one
/// made after the frame's actors (a deferred call of [`spawn_shadow`] with the actor, the
/// position and the slot as words), then the pivot's height steps, the transform is made and the
/// centre follows.
#[doc(alias = "func_80093448")]
pub fn update_model<
    W: PlayersState + EngineWorld + DeferredWorld + ModelShadowServices + ModelDrawServices,
>(
    world: &mut W,
    player: PlayerSlot,
) {
    if world.player(player).model.shadow.marker.is_none() {
        let position = world.player(player).position.get();
        let slot = world.player(player).slot.0;
        world.deferred_mut().push(
            spawn_shadow::<W>,
            &[
                SHADOW_ACTOR,
                position.x.to_bits(),
                position.y.to_bits(),
                position.z.to_bits(),
                slot as u32,
            ],
        );
    }
    world.player_mut(player).model.step_pivot();
    update_model_transform(world, player);
    world.player_mut(player).model.update_centre();
}

/// Makes the shadow of a player (`func_800927C4`, the deferred call of [`update_model`]): the
/// shadow's actor at the position, followed by the model's marker, owned by the player and at
/// the scale the model keeps for it. Nothing for a slot without a player.
///
/// # Panics
///
/// "spawn_shadow: a deferred spawn carries five words" for fewer words, and "spawn_shadow: the
/// shadow's actor was not made" where the original reads the actor through NULL (glitch
/// candidate).
#[doc(alias = "func_800927C4")]
pub fn spawn_shadow<W: PlayersState + ModelShadowServices + ModelDrawServices>(
    world: &mut W,
    words: &[u32],
) {
    let &[actor, x, y, z, slot, ..] = words else {
        panic!(
            "spawn_shadow: a deferred spawn carries five words, not {}",
            words.len()
        );
    };
    let slot = PlayerSlot(slot as i32);
    if !world.players().in_use(slot) {
        return;
    }
    let position = Vec3::new(f32::from_bits(x), f32::from_bits(y), f32::from_bits(z));
    let marker = world
        .spawn_shadow_marker(actor, &position)
        .expect("spawn_shadow: the shadow's actor was not made");
    let model = &mut world.player_mut(slot).model;
    model.shadow.marker = Some(marker);
    let scale = model.shadow.scale;
    let owner = world.player(slot).slot.0;
    world.set_shadow_owner(marker, owner);
    world.set_shadow_scale(marker, scale);
}

/// The animation of a transformation and whether it is the one of the dragon's or the player's
/// special form (`bapreload_entrypoint_1`): the table's animation; the forms 1 and 0xA set the
/// flag when the player is the dragon Kazooie; the form 0xB has the animation 0x62E then.
///
/// # Panics
///
/// "form_animation: the form {form} is beside the table" for a form the table has no row for
/// (glitch candidate: the original reads beside the table).
#[doc(alias = "bapreload_entrypoint_1")]
#[doc(alias = "_bapreload_entrypoint_1")]
pub fn form_animation<W: PlayersState + LifecycleWorld>(world: &mut W, form: i32) -> (i32, bool) {
    let animation = usize::try_from(form)
        .ok()
        .and_then(|form| world.players().appearance.models.form_models.get(form))
        .unwrap_or_else(|| panic!("form_animation: the form {form} is beside the table"))
        .animation;
    let animation = i32::from(animation);
    match form {
        1 | 0xA => (animation, world.is_dragon_kazooie()),
        0xB if world.is_dragon_kazooie() => (0x62E, false),
        _ => (animation, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> PlayerModel {
        PlayerModel {
            bone_matrices: None,
            points: None,
            skin_matrices: Some(MatrixSlot(64)),
            model_id: 0x607,
            tint_asset: 0,
            posed: false,
            draws_backpack: 0,
            instance: None,
            buffer_flip: 0,
            alpha: 255,
            facing: ModelFacing::FORWARD,
            points_filled: false,
            shown: 1,
            shown_in_own_view: 0,
            view_mode: 0,
            drawn: true,
            scale: 1.0,
            pitch: 0.0,
            roll: 0.0,
            drawn_yaw: 12.5,
            pivot: Vec3::ZERO,
            pivot_target: Vec3::ZERO,
            offset: Vec3::new(1.0, 2.0, 3.0),
            local_centre: Vec3::ZERO,
            base_radius: 0.0,
            base_draw_radius: 0.0,
            centre: Vec3::new(4.0, 5.0, 6.0),
            radius: 7.0,
            draw_radius: 0.0,
            shadow: ShadowLink {
                scale: 1.0,
                scale_changed: false,
                enabled: 0,
                enabled_changed: false,
                marker: Some(MarkerId(3)),
            },
            tint_enabled: 0,
            tint: [0; 4],
            secondary: SecondaryModel {
                bone_matrices: None,
                skin_matrices: Some(MatrixSlot(128)),
                scale: 1.0,
                model_id: 0,
                tint_asset: 0,
                instance: None,
                posed: false,
                draw_mode: DrawMode::FIRST_PERSON,
                shown: 0,
                zone: 0,
                zone_looked_up: false,
                zone_data: [0; 3],
                position: Vec3::ZERO,
                rotation: Vec3::ZERO,
            },
            yaw_override_on: 0,
            yaw_override: 9.0,
            transform: Mat4::default(),
            detail: DetailModel {
                model: 0,
                pending: 0,
                timer: 0.0,
            },
        }
    }

    #[test]
    fn readers_return_their_fields() {
        let block = model();
        assert!(block.drawn());
        assert_eq!(block.model_id(), 0x607);
        assert_eq!(block.aim_offset(), (Vec3::new(4.0, 5.0, 6.0), 7.0));
        assert_eq!(block.offset(), Vec3::new(1.0, 2.0, 3.0));
        assert_eq!((block.shown(), block.yaw_override_on()), (1, 0));
        assert_eq!(block.drawn_yaw(), 12.5);
        assert!(block.draw_mode_is(DrawMode::FIRST_PERSON));
        assert!(!block.draw_mode_is(DrawMode::DUAL));
    }

    #[test]
    fn the_yaw_override_restarts_only_on_a_change_to_on() {
        let mut block = model();
        block.set_yaw_override_on(0);
        assert_eq!((block.yaw_override_on, block.yaw_override), (0, 9.0));
        block.set_yaw_override_on(1);
        assert_eq!((block.yaw_override_on, block.yaw_override), (1, 0.0));
        block.set_yaw_override(5.0);
        block.set_yaw_override_on(1);
        assert_eq!(block.yaw_override, 5.0);
        block.set_yaw_override_on(0);
        assert_eq!((block.yaw_override_on, block.yaw_override), (0, 5.0));
    }

    #[test]
    fn the_yaw_override_compares_the_whole_argument() {
        let mut block = model();
        block.yaw_override_on = 1;
        block.set_yaw_override_on(0x101);
        assert_eq!((block.yaw_override_on, block.yaw_override), (1, 0.0));
    }

    #[test]
    fn setters_write_their_fields() {
        let mut block = model();
        block.set_draws_backpack(0x1FF);
        block.set_shown_in_own_view(-1);
        block.set_drawn_yaw(-90.0);
        block.forget_shadow();
        block.clear_skin_matrices();
        assert_eq!(block.draws_backpack, 0xFF);
        assert_eq!(block.shown_in_own_view, 0xFF);
        assert_eq!(block.drawn_yaw, 270.0);
        assert_eq!(block.shadow.marker, None);
        assert_eq!(
            (block.skin_matrices, block.secondary.skin_matrices),
            (None, None)
        );
    }
    #[test]
    fn the_rest_of_the_setters_keep_the_low_byte() {
        let mut block = model();
        block.set_tint(0x1FF, 0x100, -1, 0x80);
        block.set_tint_enabled(0x101);
        block.set_alpha(0x1FE);
        block.set_shown(0x100);
        block.set_draw_mode(0x203);
        block.set_secondary_shown(-2);
        block.set_view_mode(0x302);
        block.set_shadow_enabled(0x1FF);
        assert_eq!(block.tint, [0xFF, 0, 0xFF, 0x80]);
        assert_eq!(block.tint_enabled, 1);
        assert_eq!(block.alpha, 0xFE);
        assert_eq!(block.shown, 0);
        assert_eq!(block.secondary.draw_mode, DrawMode(3));
        assert_eq!(block.secondary.shown, 0xFE);
        assert_eq!(block.view_mode, 2);
        assert_eq!(block.shadow.enabled, 0xFF);
        assert!(block.shadow.enabled_changed);
    }

    #[test]
    fn the_shadow_scale_marks_itself_changed_only() {
        let mut block = model();
        block.shadow.scale_changed = false;
        block.shadow.enabled_changed = false;
        block.set_shadow_scale(2.5);
        assert_eq!(block.shadow.scale, 2.5);
        assert!(block.shadow.scale_changed);
        assert!(!block.shadow.enabled_changed);
    }

    #[test]
    fn the_pivot_height_sets_the_target_with_it() {
        let mut block = model();
        block.set_pivot_height(4.0);
        assert_eq!((block.pivot_height(), block.pivot_target.y), (4.0, 4.0));
        block.set_pivot_target_height(9.0);
        assert_eq!((block.pivot.y, block.pivot_target.y), (4.0, 9.0));
    }

    #[test]
    fn the_pivot_steps_toward_its_target() {
        let mut block = model();
        // Within 0.01: onto the target.
        block.pivot.y = 1.0;
        block.pivot_target.y = 1.009;
        block.step_pivot();
        assert_eq!(block.pivot.y, 1.009);
        // Exactly 0.01 away is a step of the whole distance.
        block.pivot.y = 0.0;
        block.pivot_target.y = 0.01;
        block.step_pivot();
        assert_eq!(block.pivot.y, 0.01);
        // Up to 5 away: the whole distance, up and down.
        block.pivot.y = 0.0;
        block.pivot_target.y = 5.0;
        block.step_pivot();
        assert_eq!(block.pivot.y, 5.0);
        block.pivot_target.y = 1.0;
        block.step_pivot();
        assert_eq!(block.pivot.y, 1.0);
        // Beyond 5: by 1.
        block.pivot_target.y = 10.0;
        block.step_pivot();
        assert_eq!(block.pivot.y, 2.0);
        block.pivot_target.y = -30.0;
        block.step_pivot();
        assert_eq!(block.pivot.y, 1.0);
    }

    #[test]
    fn the_scale_scales_the_radii_and_the_centre_in_place() {
        let mut block = model();
        block.base_radius = 10.0;
        block.base_draw_radius = 20.0;
        block.centre = Vec3::new(1.0, 2.0, 3.0);
        block.set_scale(2.0);
        assert_eq!(
            (block.scale(), block.radius, block.draw_radius),
            (2.0, 20.0, 40.0)
        );
        assert_eq!(block.centre, Vec3::new(2.0, 4.0, 6.0));
        // The centre is scaled where it is: the second call scales the scaled centre.
        block.set_scale(2.0);
        assert_eq!(block.centre, Vec3::new(4.0, 8.0, 12.0));
        assert_eq!(block.radius, 20.0);
    }

    #[test]
    fn the_offset_is_copied_and_its_height_set() {
        let mut block = model();
        block.set_offset(&Vec3::new(1.0, 2.0, 3.0));
        block.set_offset_height(7.0);
        assert_eq!(block.offset(), Vec3::new(1.0, 7.0, 3.0));
    }

    #[test]
    fn the_centre_follows_the_transform_of_the_local_centre() {
        let mut block = model();
        let mut transform = Mat4::default();
        for k in 0..4 {
            transform.rows[k][k] = 1.0;
        }
        transform.rows[3] = [10.0, 20.0, 30.0, 1.0];
        block.transform = transform;
        block.local_centre = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(
            block.to_world(&Vec3::new(1.0, 1.0, 1.0)),
            Vec3::new(11.0, 21.0, 31.0)
        );
        block.update_centre();
        assert_eq!(block.centre, Vec3::new(11.0, 22.0, 33.0));
    }

    #[test]
    fn the_readers_of_the_rest_return_their_fields() {
        let mut block = model();
        block.view_mode = 3;
        block.draws_backpack = 4;
        block.yaw_override = 5.5;
        block.scale = 6.5;
        block.pivot.y = 7.5;
        block.facing = ModelFacing(2);
        block.shown_in_own_view = 8;
        block.secondary.shown = 9;
        assert_eq!(block.view_mode(), 3);
        assert_eq!(block.draws_backpack(), 4);
        assert_eq!(block.yaw_override(), 5.5);
        assert_eq!(block.scale(), 6.5);
        assert_eq!(block.pivot_height(), 7.5);
        assert_eq!(block.facing(), ModelFacing(2));
        assert_eq!(block.shown_in_own_view(), 8);
        assert_eq!(block.secondary_shown(), 9);
    }
}
