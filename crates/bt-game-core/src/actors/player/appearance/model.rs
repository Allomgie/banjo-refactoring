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
use crate::actors::framework::world::{AssetRef, BoneOverridesRef, ModelRenderWorld, ModelWorld};
use crate::actors::player::appearance::model_draw::detail_model_asset;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::{Player, PlayerSlot, PlayersState, TransformationId};
use crate::session::SessionWorld;
use crate::subsystems::camera::{CameraState, player_control::player_pane};
use crate::world::manager::{LevelId, ManagerWorld, MapOptions};
use bt_core::math::matrix::Mat4;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::Vec3;
use bt_render::animation::AnimationEvaluator;
use bt_render::camera::current::MatrixSlot;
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

/// The point buffers of the player's models, cleared in place (`func_800DBEB0`).
///
/// D-4b-5 (step K0-G): [`EngineWorld`](crate::actors::framework::world::EngineWorld) gives a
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
}
