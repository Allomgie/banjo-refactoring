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

use crate::actors::framework::world::{AssetRef, EngineWorld, ModelRenderWorld, ModelWorld};
use crate::actors::player::appearance::model::DetailModelRow;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::{PlayerSlot, PlayersState};
use crate::world::manager::ManagerWorld;
use bt_assets::model::Section;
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

/// Sets the detail model: the old one is released (its hold, its cache entry and the vertex
/// instance), the new one gets its asset, a hold and a vertex instance (`func_800941C8`; 0 for
/// none). The check timer restarts and no detail is pending.
///
/// # Panics
///
/// "set_detail_model: the detail model is not in the cache" where the original asks the section of
/// an asset the cache did not give (it passes NULL on; glitch candidate).
#[doc(alias = "func_800941C8")]
pub fn set_detail_model<W: PlayersState + ModelWorld + ModelRenderWorld>(
    world: &mut W,
    player: PlayerSlot,
    model: i32,
) {
    let old = world.player(player).model.detail.model;
    if old != 0 {
        world.hold_asset(old as u16, false);
        world.free_asset(old as u16);
    }
    if let Some(instance) = world.player_mut(player).model.instance.take() {
        world.release_vertex_instance(instance);
    }
    let detail = &mut world.player_mut(player).model.detail;
    detail.model = model;
    detail.pending = 0;
    if model == 0 {
        return;
    }
    detail.timer = 0.0;
    let asset = detail_model_asset(world, player, false);
    world.hold_asset(model as u16, true);
    let has_variant = match asset {
        Some(asset) => world.model_section(asset, Section::AtOffset28).is_some(),
        None => panic!("set_detail_model: the detail model is not in the cache"),
    };
    let with_variant = world.player(player).light_query.active_flag() != 0;
    let instance = world.create_vertex_instance(
        asset,
        model as u16,
        i32::from(has_variant),
        with_variant,
        0,
        None,
    );
    world.player_mut(player).model.instance = instance;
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

/// The model id whose player gets a detail model.
const DETAIL_MODEL_ID: u32 = 0x607;

/// Chooses the detail model for a player's model: the model 0x607 gets the detail model of the row
/// the current map's entry of the detail maps names (the table's closing row, key -1, when the map
/// has none; the dragon's model for a Dragon Kazooie); any other model gets none
/// (`func_80093FD4`).
///
/// # Panics
///
/// "choose_detail_model: the detail maps have no closing row" and "choose_detail_model: the detail
/// row {row} is beside the table" where the original reads beside its tables (glitch candidates).
#[doc(alias = "func_80093FD4")]
pub fn choose_detail_model<
    W: PlayersState + ModelWorld + ModelRenderWorld + ManagerWorld + LifecycleWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    model_id: u32,
) {
    if model_id != DETAIL_MODEL_ID {
        set_detail_model(world, player, 0);
        return;
    }
    let map = i32::from(world.current_map().0);
    let tables = &world.players().appearance.models;
    let entry = tables
        .detail_maps
        .iter()
        .take_while(|entry| entry.map != -1)
        .find(|entry| i32::from(entry.map) == map)
        .or_else(|| tables.detail_maps.iter().find(|entry| entry.map == -1))
        .expect("choose_detail_model: the detail maps have no closing row");
    let row = *tables
        .detail_models
        .get(usize::try_from(entry.row).unwrap_or(usize::MAX))
        .unwrap_or_else(|| {
            panic!(
                "choose_detail_model: the detail row {} is beside the table",
                entry.row
            )
        });
    let model = detail_model_of(world, &row);
    set_detail_model(world, player, model);
}
