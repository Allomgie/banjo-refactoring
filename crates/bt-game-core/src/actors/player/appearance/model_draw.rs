//! The draw of the model and the detail model (`core2/1E6B900.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/model_draw.md` fills it in. Step K0-c ports
//! [`detail_model_of`] (`func_80093F30`, level 0). Step K0-G ports the two functions that need a
//! whole player: [`update_model_transform`] (`func_80092018`) and [`detail_model_asset`]
//! (`func_80093F7C`).
//!
//! Equivalence decision: `func_80093F30` takes the index of a row of the detail table
//! (`D_80117DD0`, two rows) and reads the table; the port takes the row itself. The table is
//! ROM content the caller owns (`ModelTables::detail_models`), and a row reference cannot lie
//! beside the table, where the original's index could.

use crate::actors::framework::world::{AssetRef, EngineWorld, ModelWorld};
use crate::actors::player::appearance::model::DetailModelRow;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::{PlayerSlot, PlayersState};
use bt_core::math::vec3::{self, Vec3};

/// The detail model of a row of the detail table: the dragon's model for a Dragon Kazooie, the
/// plain one for any other (`func_80093F30`).
#[doc(alias = "func_80093F30")]
pub fn detail_model_of<W: LifecycleWorld>(world: &mut W, row: &DetailModelRow) -> i32 {
    if world.is_dragon_kazooie() {
        row.dragon_model
    } else {
        row.model
    }
}

/// Builds the model's transform on the matrix stack and keeps it in the model block: the model
/// is placed at its offset, turned by its pitch, drawn yaw (or the yaw override) and roll, scaled,
/// and moved by the pivot plus the offset; with a yaw override the drawn yaw turns it once more
/// about the pitch axis (`func_80092018`).
///
/// # Panics
///
/// As [`MatrixStack::rotate_pitch`](bt_core::math::matrix_stack::MatrixStack::rotate_pitch), for
/// an angle beyond about 7.7e11 degrees (the matrix is left alone).
#[doc(alias = "func_80092018")]
pub fn update_model_transform<W: PlayersState + EngineWorld>(world: &mut W, player: PlayerSlot) {
    let model = &world.player(player).model;
    let yaw = if model.yaw_override_on != 0 {
        model.yaw_override
    } else {
        model.drawn_yaw
    };
    let rotation = Vec3::new(model.pitch, yaw, model.roll);
    let (offset, scale, overridden, drawn_yaw) = (
        model.offset,
        model.scale,
        model.yaw_override_on != 0,
        model.drawn_yaw,
    );
    let mut pivot = Vec3::ZERO;
    vec3::add(&mut pivot, &model.pivot, &offset);
    let stack = world.matrix_stack_mut();
    stack.reset_to_identity();
    stack.apply_transform(Some(&offset), Some(&rotation), scale, Some(&pivot));
    if overridden {
        stack.rotate_pitch(drawn_yaw);
    }
    let mut transform = world.player(player).model.transform;
    world.matrix_stack_mut().get(&mut transform);
    world.player_mut(player).model.transform = transform;
}

/// The asset of the detail model, with its use ended at once unless the caller keeps it in use
/// (`func_80093F7C`).
#[doc(alias = "func_80093F7C")]
pub fn detail_model_asset<W: PlayersState + ModelWorld>(
    world: &mut W,
    player: PlayerSlot,
    keep_in_use: bool,
) -> Option<AssetRef> {
    let id = world.player(player).model.detail.model as u16;
    let asset = world.cached_asset(id);
    if !keep_in_use {
        world.end_asset_use(id);
    }
    asset
}
