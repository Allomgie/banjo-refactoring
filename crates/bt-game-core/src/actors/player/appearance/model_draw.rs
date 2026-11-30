//! The draw of the model and the detail model (`core2/1E6B900.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/model_draw.md` fills it in. Step K0-c ports
//! [`detail_model_of`] (`func_80093F30`, level 0). Step K0-G ports the two functions that need a
//! whole player: [`update_model_transform`] (`func_80092018`) and [`detail_model_asset`]
//! (`func_80093F7C`). The rest of the unit (wave 4c, `rest_g5_model_draw`) is the drawn yaw and
//! the placement ([`Player::update_drawn_yaw`], [`Player::model_placement`],
//! [`Player::model_draw_frame`]), the pre-draw hooks ([`mark_drawn`],
//! [`mark_drawn_with_points`]), the alpha ([`model_alpha`]), the draw ([`draw_model`] with its
//! helpers, the split draw and the first person's arms) and the detail model's choice by the
//! view's distance ([`update_detail_model`], [`detail_fits`]).
//!
//! What the draw asks of other modules of the player goes the way the group's rule says: the
//! animation, the model's asset look-ups and the face's part selectors are called directly (the
//! same module group `appearance`); the shadow's two setters (`effects`) and everything outside
//! the player go through [`ModelDrawServices`], one method per original callee (D-4b-5), or
//! through the existing world traits.
//!
//! Equivalence decisions (rest): the original's display list word is the frame's matrix cursor
//! as well (`func_8009375C` reads the cursor 4 bytes into it); the port reads the cursor from
//! [`GfxWorld::matrix_cursor`] and passes the list on to the render world. A pane of -1 is `None`
//! ([`ModelDrawServices::current_pane`]).
//!
//! Equivalence decision: `func_80093F30` takes the index of a row of the detail table
//! (`D_80117DD0`, two rows) and reads the table; the port takes the row itself. The table is
//! ROM content the caller owns (`ModelTables::detail_models`), and a row reference cannot lie
//! beside the table, where the original's index could.

use crate::actors::framework::components::BoneMatricesId as FrameworkBoneMatricesId;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{
    AssetRef, EngineWorld, GfxWorld, ModelRenderWorld, ModelSectionRef, ModelWorld,
};
use crate::actors::player::appearance::animation::{
    AnimationBounds, ControllerChoice, evaluate_animation, evaluate_secondary,
};
use crate::actors::player::appearance::backpack::draw_backpack;
use crate::actors::player::appearance::face::{apply_appearance, apply_part_selectors};
use crate::actors::player::appearance::model::{
    DetailModelRow, DrawMode, ModelFacing, model_asset, secondary_model_asset,
};
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::{OptionalComponent, Player, PlayerSlot, PlayersState};
use crate::subsystems::camera::{CameraState, ViewWorld, player_control::player_pane};
use crate::world::manager::ManagerWorld;
use crate::world::scene::MapZoneWorld;
use bt_assets::model::Section;
use bt_core::math::float::truncate_to_u32;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};
use bt_render::animation::controller::AnimationController;
use bt_render::animation::pose_cache::PoseCache;
use bt_render::animation::{AnimationEvaluator, PosedModelDrawing};
use bt_render::camera::current::MatrixSlot;
use bt_render::gfx::display_list::DisplayList;
use bt_render::gfx::split_screen::ViewHandle;
use bt_render::model::vertex_instances::InstanceId;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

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

/// T10. Where and how the model is placed in a frame (`func_8009216C`, `func_80093ECC`): the
/// original writes both vectors through its pointers (plan O6: returned).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModelPlacement {
    /// The player's position.
    pub position: Vec3,
    /// The pitch, the drawn yaw and the roll, in this order.
    pub rotation: Vec3,
}

/// T11. What the split draw decided for the pane (the local of `func_80093AB8`) \[O2: the three
/// values the switch stores\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneDraw {
    /// 0: nothing is drawn.
    Nothing,
    /// 1: the models are drawn without the visibility and zone tests.
    Unculled,
    /// 3: the models are drawn when the visibility and zone tests pass.
    Culled,
}

/// Which of the player's two models a call is about (`func_8009375C`, `func_80093864`: the
/// original's `slot` 0 and 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelSlot {
    /// 0: the player's own model.
    Primary,
    /// 1: the second model.
    Secondary,
}

impl<W: AnimationEvaluator> Player<W> {
    /// Sets the drawn yaw by the facing: the player's yaw, turned by 180 degrees for the backward
    /// facing, and left alone for the fixed one (`func_800920F0`).
    ///
    /// \[D\] The original's callers pass no argument (the player stays in `$a0`); the port takes
    /// `self`.
    ///
    /// # Panics
    ///
    /// As [`normalize_degrees`], for a yaw of 7.7e11 degrees or more (backward facing).
    #[doc(alias = "func_800920F0")]
    pub fn update_drawn_yaw(&mut self) {
        let yaw = self.yaw.get();
        match self.model.facing {
            ModelFacing::FIXED => {}
            ModelFacing::BACKWARD => self.model.drawn_yaw = normalize_degrees(yaw + 180.0),
            _ => self.model.drawn_yaw = yaw,
        }
    }

    /// The drawn yaw, the roll and the pitch go into the block; the model's position and
    /// rotation are the player's position and the pitch, the drawn yaw and the roll
    /// (`func_8009216C`; plan O6: returned).
    ///
    /// # Panics
    ///
    /// As [`Player::update_drawn_yaw`].
    #[doc(alias = "func_8009216C")]
    pub fn model_placement(&mut self) -> ModelPlacement {
        self.update_drawn_yaw();
        self.model.roll = self.roll.get();
        self.model.pitch = self.pitch.get();
        let mut rotation = Vec3::ZERO;
        vec3::set(
            &mut rotation,
            self.model.pitch,
            self.model.drawn_yaw,
            self.model.roll,
        );
        ModelPlacement {
            position: self.position.get(),
            rotation,
        }
    }

    /// The placement, the pivot and the scale of the model, the position and the pivot moved by
    /// the offset (`func_80093ECC`; plan O6: returned). No caller in the game (decomp dd255b2).
    ///
    /// # Panics
    ///
    /// As [`Player::update_drawn_yaw`].
    #[doc(alias = "func_80093ECC")]
    pub fn model_draw_frame(&mut self) -> (ModelPlacement, Vec3, f32) {
        let mut placement = self.model_placement();
        let mut pivot = self.model.pivot;
        vec3::add_assign(&mut placement.position, &self.model.offset);
        vec3::add_assign(&mut pivot, &self.model.offset);
        (placement, pivot, self.model.scale)
    }
}

/// What the draw asks of the rest of the game, one method per original callee (D-4b-5): the
/// render settings the player's draw needs, the panes and views, the light, the streaming of the
/// detail model, the shadow's setters (`effects`), the first person's arms (4d) and the heap.
pub trait ModelDrawServices {
    /// `func_800A89F8` (`SplitScreen::current`). The pane that is drawn now; `None` for the
    /// original's -1.
    fn current_pane(&mut self) -> Option<usize>;
    /// `func_800A88C4` (`SplitScreen::bind_view`). Binds a view to a pane and gives back the view
    /// that was bound (`GfxWorld::bind_pane_view` gives it up).
    fn bind_view(&mut self, pane: usize, view: Option<ViewHandle>) -> Option<ViewHandle>;
    /// `func_800A2540` (`PlayerLightQuery::prepare_draw`). Sets the model renderer up for the
    /// player's light and the fade alpha.
    fn prepare_player_light(&mut self, player: PlayerSlot, alpha: i32);
    /// `func_800E3E8C` (`bt_render::camera::current::sphere_is_visible`). Whether a sphere may be
    /// visible.
    fn sphere_visible(&mut self, centre: &Vec3, radius: f32) -> bool;
    /// `func_800DF464` (`DrawSettings::set_draw_distance_scale`). The factor on the draw distance
    /// of a far model.
    fn set_draw_distance_scale(&mut self, scale: f32);
    /// `func_800DF4CC` (`DrawSettings::set_extra_rotation`). The extra transform of the next draw
    /// is a rotation about the three axes.
    fn set_extra_rotation(&mut self, rotation: &Vec3);
    /// `func_800DF574` (`DrawSettings::set_lod_level`). The level of the level-of-detail commands.
    fn set_lod_level(&mut self, level: i16);
    /// `func_800DE448` (`ModelDraw::draw`) with the pivot the player's draws pass. Draws a model;
    /// whether it was drawn (`ModelRenderWorld::draw_model`'s `offset` has two floats).
    fn draw_model_with_pivot(
        &mut self,
        list: &mut DisplayList,
        position: &Vec3,
        rotation: &Vec3,
        scale: f32,
        pivot: Option<&Vec3>,
        model: Option<AssetRef>,
    ) -> bool;
    /// `func_800E488C` (`bt_assets::cache::stream`). Steps the stream of an asset in; whether it
    /// is in.
    fn step_stream(&mut self, asset: i32) -> bool;
    /// `func_800E4BB8` (`bt_assets::cache::stream`). Cancels the stream of an asset.
    fn cancel_stream(&mut self, asset: i32);
    /// `func_8001BDAC` (`bt_core::memory::largest_free_block`; D-20: a world query). The size of
    /// the largest free block of the heap.
    fn largest_free_block(&mut self) -> i32;
    /// `func_800AE080`. The handle of the model's bone matrices (0 for none), looked up apart from
    /// the setting of them ([`ModelRenderWorld::set_bone_matrices`] does both in one call): the
    /// original looks the second model's up before it tests the asset.
    fn bone_matrices_handle(&mut self, matrices: Option<FrameworkBoneMatricesId>) -> u32;
    /// `func_800DF72C`. Sets the bone matrices of the draw from a handle of
    /// [`bone_matrices_handle`](Self::bone_matrices_handle).
    fn set_bone_matrices_handle(&mut self, handle: u32);
    /// `func_800A7108` (`effects::shadow::set_shadow_scale`). Sets the scale of a shadow.
    fn set_shadow_scale(&mut self, marker: MarkerId, scale: f32);
    /// `func_800A7130` (`effects::shadow::set_shadow_enabled`). Switches a shadow on or off.
    fn set_shadow_enabled(&mut self, marker: MarkerId, enabled: i32);
    /// `_bsfirstp_entrypoint_1` (4d, `PlayerStatesWorld::first_person_pose`). Poses the first
    /// person's model (`which` 0: the player's, 1: the arms).
    fn first_person_pose(&mut self, player: PlayerSlot, which: i32);
    /// `_bsfirstp_entrypoint_0` (4d, `PlayerStatesWorld::first_person_arms`). The position and
    /// the rotation of the first person's arms (the original writes both through its pointers;
    /// plan O6: returned).
    fn first_person_arms(&mut self, player: PlayerSlot) -> (Vec3, Vec3);
}

/// The bounds of the unit's world functions: the model's, the animation's, the render settings',
/// the gfx, view and zone worlds and [`ModelDrawServices`].
pub trait DrawBounds:
    AnimationBounds
    + ModelWorld
    + ModelRenderWorld
    + PosedModelDrawing<Skeleton = ModelSectionRef>
    + GfxWorld
    + CameraState
    + ViewWorld
    + MapZoneWorld
    + LifecycleWorld
    + ModelDrawServices
{
}
impl<
    W: AnimationBounds
        + ModelWorld
        + ModelRenderWorld
        + PosedModelDrawing<Skeleton = ModelSectionRef>
        + GfxWorld
        + CameraState
        + ViewWorld
        + MapZoneWorld
        + LifecycleWorld
        + ModelDrawServices,
> DrawBounds for W
{
}

/// The pre-draw hook of the second model (`func_80092224`): the model counts as drawn.
#[doc(alias = "func_80092224")]
pub fn mark_drawn<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).model.drawn = true;
}

/// The pre-draw hook of the player's model (`func_80092234`): the model counts as drawn and its
/// points as filled.
#[doc(alias = "func_80092234")]
pub fn mark_drawn_with_points<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let model = &mut world.player_mut(player).model;
    model.drawn = true;
    model.points_filled = true;
}

/// The pane's number the original compares with a player's pane: -1 for no pane.
fn pane_number(pane: Option<usize>) -> i32 {
    pane.map_or(-1, |pane| pane as i32)
}

/// The model's alpha, 0 to 255: the tint's alpha with the tint on, else the model's own; with the
/// invisibility's component on, scaled by the invisibility's alpha (the second part's in the
/// first person's draw mode when the pane drawn is the player's) (`func_80092258`).
///
/// # Panics
///
/// As [`truncate_to_u32`], where the console stops: for a scaled alpha of 2^31 or more, NaN or a
/// subnormal one (not reachable in the game: the invisibility's alpha is kept in 0 to 1). A
/// negative one gives 0 (above -1.0) or 0xFF (from -1.0).
#[doc(alias = "func_80092258")]
pub fn model_alpha<W: PlayersState + CameraState + ModelDrawServices>(
    world: &mut W,
    player: PlayerSlot,
) -> i32 {
    let model = &world.player(player).model;
    let mut alpha = if model.tint_enabled != 0 {
        f32::from(model.tint[3])
    } else {
        f32::from(model.alpha)
    };
    if world
        .player(player)
        .switches
        .get(OptionalComponent::Invisibility)
        != 0
    {
        let mut part = 0;
        if world
            .player(player)
            .model
            .draw_mode_is(DrawMode::FIRST_PERSON)
        {
            let current = world.current_pane();
            if player_pane(world, player) == pane_number(current) {
                part = 1;
            }
        }
        alpha *= world.player(player).invisibility.alpha(part);
    }
    (truncate_to_u32(alpha) & 0xFF) as i32
}

/// Calls `call` with one of a player's controllers taken out of its block, the world's pose cache
/// taken out of the world, and the world; puts both back afterwards (the same as the animation's
/// own helper, which is private to its module).
///
/// # Panics
///
/// If the player has no such controller (the original reads through NULL).
fn with_controller<W, R>(
    world: &mut W,
    player: PlayerSlot,
    which: ControllerChoice,
    call: impl FnOnce(&mut AnimationController<W>, &mut PoseCache, &mut W) -> R,
) -> R
where
    W: AnimationBounds,
{
    let block = &mut world.player_mut(player).animation;
    let mut controller = match which {
        ControllerChoice::Primary => block.controller.take(),
        ControllerChoice::Secondary => block.secondary.take(),
    }
    .unwrap_or_else(|| panic!("model draw: the player has no {which:?} controller"));
    let mut cache = std::mem::take(world.pose_cache_mut());
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        call(&mut controller, &mut cache, world)
    }));
    *world.pose_cache_mut() = cache;
    let block = &mut world.player_mut(player).animation;
    match which {
        ControllerChoice::Primary => block.controller = Some(controller),
        ControllerChoice::Secondary => block.secondary = Some(controller),
    }
    outcome.unwrap_or_else(|panic| resume_unwind(panic))
}

/// Builds the bone matrices of a model from a controller's current pose, with the model's
/// transform overrides (`func_8008C200` with the skeleton of the asset, `func_800B27E0`).
///
/// # Panics
///
/// "{who}: the model has no bone matrices", "{who}: the model is not in the cache" and
/// "{who}: the model has no skeleton" where the original goes on through NULL (glitch candidates).
fn build_matrices<W: DrawBounds>(
    world: &mut W,
    player: PlayerSlot,
    which: ControllerChoice,
    matrices: i16,
    asset: Option<AssetRef>,
    who: &str,
) {
    let asset = asset.unwrap_or_else(|| panic!("{who}: the model is not in the cache"));
    let skeleton = world
        .model_section(asset, Section::Skeleton)
        .unwrap_or_else(|| panic!("{who}: the model has no skeleton"));
    with_controller(world, player, which, |controller, cache, world| {
        controller
            .animation()
            .build_bone_matrices_with_overrides(matrices, skeleton, cache, world);
    });
}

/// The framework's id of a player's bone matrices.
fn framework_matrices(
    matrices: Option<crate::actors::player::appearance::model::BoneMatricesId>,
) -> Option<FrameworkBoneMatricesId> {
    matrices.map(|id| FrameworkBoneMatricesId(id.0))
}

/// The id of a player's bone matrices as the original's halfword.
fn matrices_word(
    matrices: Option<crate::actors::player::appearance::model::BoneMatricesId>,
    who: &str,
) -> i16 {
    matrices
        .unwrap_or_else(|| panic!("{who}: the model has no bone matrices"))
        .0
        .get() as i16
}

/// Sets the draw's colour state: the player's light (with the alpha), the draw distance's factor
/// 2, the point buffer (with `with_points`, unless the points are filled already), the render
/// mode 1 and, with the tint on, the tint as the environment colour (`func_800923A8`).
///
/// # Panics
///
/// As [`model_alpha`].
#[doc(alias = "func_800923A8")]
pub fn set_draw_colour<W: DrawBounds>(world: &mut W, player: PlayerSlot, with_points: bool) {
    let alpha_word = model_alpha(world, player);
    let alpha = alpha_word as u8;
    world.prepare_player_light(player, alpha_word);
    world.set_draw_distance_scale(2.0);
    if with_points {
        let model = &world.player(player).model;
        if !model.points_filled {
            let points = model.points;
            world.set_point_buffer(points);
        }
    }
    world.set_render_mode(1);
    let model = &world.player(player).model;
    if model.tint_enabled != 0 {
        let [red, green, blue, _] = model.tint;
        world.set_env_colour(red, green, blue, i32::from(alpha));
    }
}

/// Draws the player's model (`func_80092444`, the lifecycle's draw): with a second model's draw
/// mode other than 0, the split draw by pane; else, when the player's own pane is not the one
/// drawn or the model is drawn in the own pane too, and the model is shown: the shadow's pending
/// changes, the placement, the detail model's check by the view's distance, and, when the model
/// is in sight and has a model asset, its pose (once per frame), its appearance, the yaw
/// override's extra rotation, the vertex block, bone matrices, pre-draw hook, colour state,
/// packed vertices, the frustum test off and the draw, then the backpack's draw with the
/// backpack's own colour state.
///
/// # Panics
///
/// "draw_model: the model has no vertex instance" for a model without one (the original reads
/// the packed vertices of instance 0), "draw_model: the model is not in the cache", and as
/// [`model_alpha`], [`Player::model_placement`] and [`draw_split`].
#[doc(alias = "func_80092444")]
pub fn draw_model<W: DrawBounds>(world: &mut W, player: PlayerSlot, list: &mut DisplayList) {
    if world.player(player).model.secondary.draw_mode != DrawMode::SINGLE {
        draw_split(world, player, list);
        return;
    }
    let current = world.current_pane();
    if pane_number(current) == player_pane(world, player)
        && world.player(player).model.shown_in_own_view == 0
    {
        return;
    }
    if world.player(player).model.shown == 0 {
        return;
    }
    pass_shadow_changes(world, player);
    let scale = world.player(player).model.scale;
    let placement = world.player_mut(player).model_placement();
    let (mut position, mut rotation) = (placement.position, placement.rotation);
    update_detail_model(world, player, &position);
    let model = &world.player(player).model;
    let (mut pivot, offset) = (model.pivot, model.offset);
    vec3::add_assign(&mut position, &offset);
    vec3::add_assign(&mut pivot, &offset);
    let radius = world.player(player).model.scale * world.player(player).model.draw_radius;
    if !(world.sphere_visible(&position, radius) && world.player(player).model.model_id != 0) {
        return;
    }
    let asset = model_asset(world, player, true);
    pose_primary(world, player, asset);
    apply_appearance(world, player);
    let model = &world.player(player).model;
    if model.yaw_override_on != 0 {
        let override_yaw = model.yaw_override;
        let mut extra = Vec3::ZERO;
        vec3::set(&mut extra, 0.0, rotation.y, 0.0);
        rotation.y = override_yaw;
        world.set_extra_rotation(&extra);
    }
    let instance = world.player(player).model.instance;
    if instance.is_some() {
        let buffer = world.instance_buffer(instance, 0);
        world.set_vertex_block(buffer);
    }
    let matrices = framework_matrices(world.player(player).model.bone_matrices);
    world.set_bone_matrices(matrices);
    world.set_player_pre_draw_hook(mark_drawn_with_points::<W>, player);
    set_draw_colour(world, player, true);
    world.set_packed_vertices_of(instance.expect("draw_model: the model has no vertex instance"));
    world.set_frustum_test(false);
    world.draw_model_with_pivot(list, &position, &rotation, scale, Some(&pivot), asset);
    if world.player(player).model.draws_backpack != 0 {
        set_draw_colour(world, player, false);
        draw_backpack(world, player, list, &position, &rotation, Some(&pivot));
    }
}

/// Helper of [`draw_model`]: poses the player's model unless it is posed in this frame: the
/// animation's evaluation, then the bone matrices from its pose; the buffer flips (the
/// original's part of `func_80092444` before the model's appearance).
///
/// # Panics
///
/// "draw_model: the model has no bone matrices", "draw_model: the model is not in the cache" and
/// "draw_model: the model has no skeleton" (glitch candidates), and as
/// [`evaluate_animation`].
fn pose_primary<W: DrawBounds>(world: &mut W, player: PlayerSlot, asset: Option<AssetRef>) {
    if !world.player(player).model.posed {
        evaluate_animation(world, player);
        let matrices = matrices_word(world.player(player).model.bone_matrices, "draw_model");
        build_matrices(
            world,
            player,
            ControllerChoice::Primary,
            matrices,
            asset,
            "draw_model",
        );
        world.player_mut(player).model.buffer_flip ^= 1;
    }
    world.player_mut(player).model.posed = true;
}

/// Poses one of the player's two models: the skin matrices are the frame's matrix cursor and
/// the first matrix is the model's own, so the skin matrices start 0x40 bytes on; the model is
/// posed, the bone matrices are built from the controller's pose and copied into the frame's
/// pool (`func_8009375C`).
///
/// # Panics
///
/// "pose_slot: the model has no bone matrices", "pose_slot: the model is not in the cache" and
/// "pose_slot: the model has no skeleton" (glitch candidates), and as `with_controller`.
#[doc(alias = "func_8009375C")]
pub fn pose_slot<W: DrawBounds>(world: &mut W, player: PlayerSlot, slot: ModelSlot) {
    let cursor = world.matrix_cursor();
    let skin = Some(MatrixSlot(cursor.0.wrapping_add(SKIN_MATRICES_OFFSET)));
    let (asset, matrices, which) = match slot {
        ModelSlot::Primary => {
            let asset = model_asset(world, player, false);
            let model = &mut world.player_mut(player).model;
            model.posed = true;
            model.skin_matrices = skin;
            (asset, model.bone_matrices, ControllerChoice::Primary)
        }
        ModelSlot::Secondary => {
            let asset = secondary_model_asset(world, player);
            let secondary = &mut world.player_mut(player).model.secondary;
            secondary.posed = true;
            secondary.skin_matrices = skin;
            (asset, secondary.bone_matrices, ControllerChoice::Secondary)
        }
    };
    let id = matrices_word(matrices, "pose_slot");
    build_matrices(world, player, which, id, asset, "pose_slot");
    let matrices = framework_matrices(matrices).expect("pose_slot: the model has bone matrices");
    world.copy_bone_matrices_to_pool(matrices);
}

/// The offset of the skin matrices from the frame's matrix cursor: the first matrix the copy
/// writes is the model's own, the skin matrices follow it.
const SKIN_MATRICES_OFFSET: u32 = 0x40;

/// Helper of [`draw_model`]: the shadow's two pending changes, the new scale first; with a
/// shadow (a marker) only (`func_80092444`'s first part).
fn pass_shadow_changes<W: DrawBounds>(world: &mut W, player: PlayerSlot) {
    let shadow = &mut world.player_mut(player).model.shadow;
    let Some(marker) = shadow.marker else {
        return;
    };
    if shadow.scale_changed {
        shadow.scale_changed = false;
        let scale = shadow.scale;
        world.set_shadow_scale(marker, scale);
    } else if shadow.enabled_changed {
        shadow.enabled_changed = false;
        let enabled = i32::from(shadow.enabled);
        world.set_shadow_enabled(marker, enabled);
    }
}

/// Draws one of the player's two models: the placement (the player's for the own model, the
/// stored one for the second), the render settings of the slot (packed vertices and vertex block,
/// skin and bone matrices, the appearance or the part selectors, the pre-draw hook), the colour
/// state and the draw with the pivot moved by the offset (`func_80093864`). Without a model
/// asset nothing is set or drawn.
///
/// # Panics
///
/// As [`model_alpha`] and [`Player::model_placement`].
#[doc(alias = "func_80093864")]
pub fn draw_slot<W: DrawBounds>(
    world: &mut W,
    player: PlayerSlot,
    list: &mut DisplayList,
    slot: ModelSlot,
) {
    let (position, rotation, scale, asset) = match slot {
        ModelSlot::Primary => {
            let placement = world.player_mut(player).model_placement();
            let scale = world.player(player).model.scale;
            let asset = model_asset(world, player, true);
            let matrices = framework_matrices(world.player(player).model.bone_matrices);
            let handle = world.bone_matrices_handle(matrices);
            if asset.is_some() {
                let model = &world.player(player).model;
                let (instance, skin) = (model.instance, model.skin_matrices);
                set_instance_buffers(world, instance);
                world.set_skin_matrices(skin);
                world.set_bone_matrices_handle(handle);
                apply_appearance(world, player);
                world.set_player_pre_draw_hook(mark_drawn_with_points::<W>, player);
                world.set_frustum_test(false);
                if world.cameras().views.pane_count() == 1 {
                    world.set_lod_level(1);
                }
            }
            (placement.position, placement.rotation, scale, asset)
        }
        ModelSlot::Secondary => {
            let secondary = world.player(player).model.secondary;
            let asset = secondary_model_asset(world, player);
            let handle = world.bone_matrices_handle(framework_matrices(secondary.bone_matrices));
            if asset.is_some() {
                set_instance_buffers(world, secondary.instance);
                world.set_skin_matrices(secondary.skin_matrices);
                world.set_bone_matrices_handle(handle);
                world.clear_part_selectors();
                world.set_player_pre_draw_hook(mark_drawn::<W>, player);
                apply_part_selectors(world, player, i32::from(secondary.model_id));
            }
            (
                secondary.position,
                secondary.rotation,
                secondary.scale,
                asset,
            )
        }
    };
    let model = &world.player(player).model;
    let (mut position, mut pivot, offset) = (position, model.pivot, model.offset);
    vec3::add_assign(&mut position, &offset);
    vec3::add_assign(&mut pivot, &offset);
    if asset.is_some() {
        set_draw_colour(world, player, slot == ModelSlot::Primary);
        world.draw_model_with_pivot(list, &position, &rotation, scale, Some(&pivot), asset);
    }
}

/// Helper of [`draw_slot`]: the instance's packed vertices and its first vertex buffer, for a
/// model with an instance.
fn set_instance_buffers<W: ModelRenderWorld>(world: &mut W, instance: Option<InstanceId>) {
    if let Some(id) = instance {
        world.set_packed_vertices_of(id);
        let buffer = world.instance_buffer(instance, 0);
        world.set_vertex_block(buffer);
    }
}

/// Draws the player's model by pane and zone, for the second model's draw modes 1 to 3
/// (`func_80093AB8`): nothing unless the model is shown; what the pane draws (`pane_draw`);
/// with the visibility and zone tests (`passes_zone_test`) for the culled choice; then, by the
/// mode, the player's model (posed once per frame) and, in the dual mode, the second model at the
/// placement, or only the player's model in the first person's modes (with the culled choice).
///
/// # Panics
///
/// As `pane_draw`, [`model_alpha`], [`pose_slot`], [`draw_slot`] and `with_controller`.
#[doc(alias = "func_80093AB8")]
pub fn draw_split<W: DrawBounds>(world: &mut W, player: PlayerSlot, list: &mut DisplayList) {
    if world.player(player).model.shown == 0 {
        return;
    }
    let current = world.current_pane();
    let choice = pane_draw(world, player, current);
    match choice {
        PaneDraw::Nothing => return,
        PaneDraw::Unculled => {}
        PaneDraw::Culled => {
            if !passes_zone_test(world, player) {
                return;
            }
        }
    }
    let model = &world.player(player).model;
    match model.secondary.draw_mode {
        DrawMode::DUAL => {
            if model.shown_in_own_view != 0 || player_pane(world, player) != pane_number(current) {
                if !world.player(player).model.posed {
                    evaluate_animation(world, player);
                    pose_slot(world, player, ModelSlot::Primary);
                }
                draw_slot(world, player, list, ModelSlot::Primary);
                if world.player(player).model.secondary.shown != 0 {
                    let placement = world.player_mut(player).model_placement();
                    let secondary = &mut world.player_mut(player).model.secondary;
                    secondary.position = placement.position;
                    secondary.rotation = placement.rotation;
                    if !secondary.posed {
                        evaluate_secondary(world, player);
                        pose_slot(world, player, ModelSlot::Secondary);
                    }
                    draw_slot(world, player, list, ModelSlot::Secondary);
                }
            }
        }
        DrawMode::FIRST_PERSON | DrawMode::FIRST_PERSON_OPAQUE if choice == PaneDraw::Culled => {
            if !model.posed {
                world.first_person_pose(player, 0);
                pose_slot(world, player, ModelSlot::Primary);
            }
            draw_slot(world, player, list, ModelSlot::Primary);
        }
        _ => {}
    }
}

/// Helper of [`draw_split`]: what the pane draws. The dual mode is culled; in the first person's
/// modes the view mode decides: 0 culled, 1 culled but, in the player's own pane, the second
/// model's flag draws it unculled and a model not drawn in the own pane draws nothing.
///
/// # Panics
///
/// "pane_draw: the draw mode {mode} leaves the pane's draw unset" and "pane_draw: the view mode
/// {mode} leaves the pane's draw unset" where the original's local stays unwritten (glitch
/// candidates).
fn pane_draw<W: PlayersState + CameraState>(
    world: &mut W,
    player: PlayerSlot,
    current: Option<usize>,
) -> PaneDraw {
    let model = &world.player(player).model;
    let (draw_mode, view_mode) = (model.secondary.draw_mode, model.view_mode);
    let (shown, own_view) = (model.secondary.shown, model.shown_in_own_view);
    match draw_mode {
        DrawMode::DUAL => PaneDraw::Culled,
        DrawMode::FIRST_PERSON | DrawMode::FIRST_PERSON_OPAQUE => match view_mode {
            0 => PaneDraw::Culled,
            1 => {
                let mut draw = PaneDraw::Culled;
                if player_pane(world, player) == pane_number(current) {
                    if shown != 0 {
                        draw = PaneDraw::Unculled;
                    } else if own_view == 0 {
                        draw = PaneDraw::Nothing;
                    }
                }
                draw
            }
            other => panic!("pane_draw: the view mode {other} leaves the pane's draw unset"),
        },
        DrawMode(other) => panic!("pane_draw: the draw mode {other} leaves the pane's draw unset"),
    }
}

/// Helper of [`draw_split`]: whether the player's model may be seen: the sphere around the
/// player's position is visible and, in a map with zones, the zone of the model's centre is shown
/// (looked up once per frame).
fn passes_zone_test<W: PlayersState + ModelDrawServices + MapZoneWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    let mut position = world.player(player).position.get();
    let model = &world.player(player).model;
    let (radius, centre) = (model.scale * model.draw_radius, model.centre);
    if !world.sphere_visible(&position, radius) {
        return false;
    }
    let Some(set) = world.zone_set() else {
        return true;
    };
    let secondary = &mut world.player_mut(player).model.secondary;
    if !secondary.zone_looked_up {
        secondary.zone_looked_up = true;
        let mut data = secondary.zone_data;
        vec3::add_assign(&mut position, &centre);
        let zone = world.zone_at(set, &position, &mut data);
        let secondary = &mut world.player_mut(player).model.secondary;
        secondary.zone = zone;
        secondary.zone_data = data;
    }
    let secondary = &world.player(player).model.secondary;
    let (zone, data) = (secondary.zone, secondary.zone_data);
    zone == 0 || world.zone_visible(set, &data, zone)
}

/// Draws the first person's arms in the player's own view: the pane drawn now gets the player's
/// look view (and the perspective), the arms are posed (once per frame) and drawn, and the
/// pane's view and the perspective are put back (`func_80093E18`).
///
/// # Panics
///
/// "draw_first_person_arms: no pane is drawn now" where the original binds beside the panes
/// (glitch candidate), and as [`pose_slot`] and [`draw_slot`].
#[doc(alias = "func_80093E18")]
pub fn draw_first_person_arms<W: DrawBounds>(
    world: &mut W,
    player: PlayerSlot,
    list: &mut DisplayList,
) {
    let pane = world
        .current_pane()
        .expect("draw_first_person_arms: no pane is drawn now");
    let view = world.player(player).camera.look_view();
    let previous = world.bind_view(pane, view);
    world.load_perspective(list);
    if !world.player(player).model.secondary.posed {
        world.first_person_pose(player, 1);
        let (position, rotation) = world.first_person_arms(player);
        let secondary = &mut world.player_mut(player).model.secondary;
        secondary.position = position;
        secondary.rotation = rotation;
        pose_slot(world, player, ModelSlot::Secondary);
    }
    draw_slot(world, player, list, ModelSlot::Secondary);
    world.bind_view(pane, previous);
    world.load_perspective(list);
}

/// Chooses the detail model of the player's model by the distance of the view to `position`:
/// every `timer` run-out, the last row whose distance the view's distance has reached; a
/// different detail model that fits ([`detail_fits`]) is streamed in (an older pending stream
/// is cancelled) and set when it is in; one that does not fit, or no change, cancels the pending
/// stream (`func_80094070`).
///
/// # Panics
///
/// "update_detail_model: the distance is below the first row of the table" where the original
/// reads the row before the table (glitch candidate), and as [`detail_model_of`] and
/// [`set_detail_model`].
#[doc(alias = "func_80094070")]
pub fn update_detail_model<
    W: PlayersState
        + EngineWorld
        + ViewWorld
        + ModelWorld
        + ModelRenderWorld
        + LifecycleWorld
        + ModelDrawServices,
>(
    world: &mut W,
    player: PlayerSlot,
    position: &Vec3,
) {
    let detail = world.player(player).model.detail;
    if detail.model == 0 {
        return;
    }
    let mut timer = detail.timer;
    let expired = world.frame_time().step_timer_or_expire(&mut timer);
    world.player_mut(player).model.detail.timer = timer;
    if !expired {
        return;
    }
    let view = world.camera_position();
    let distance = vec3::distance(position, &view);
    let rows = world.players().appearance.models.detail_models.clone();
    let mut row = 0;
    while row < 2 {
        let reached = rows
            .get(row)
            .unwrap_or_else(|| panic!("update_detail_model: the table has no row {row}"));
        if distance < reached.distance {
            break;
        }
        row += 1;
    }
    let Some(row) = row.checked_sub(1) else {
        panic!("update_detail_model: the distance is below the first row of the table");
    };
    let variant = detail_model_of(world, &rows[row]);
    let model = world.player(player).model.detail.model;
    let pending = world.player(player).model.detail.pending;
    if variant != model && detail_fits(world, player, row) {
        if pending != 0 && variant != pending {
            world.cancel_stream(pending);
        }
        world.player_mut(player).model.detail.pending = variant;
        if world.step_stream(variant) {
            set_detail_model(world, player, variant);
        }
    } else if pending != 0 {
        world.cancel_stream(pending);
        world.player_mut(player).model.detail.pending = 0;
    }
}

/// Whether the largest free block of the heap, with the memory of the pending detail model added
/// back, leaves room for the detail model of a row of the table: at least 0x32001 bytes
/// (`func_800942D0`; D-20: the free block is a world query, the pending detail's memory is the
/// row's).
///
/// # Panics
///
/// "detail_fits: the table has no row {row}" for a row beside the table (glitch candidate).
#[doc(alias = "func_800942D0")]
pub fn detail_fits<W: PlayersState + ModelDrawServices>(
    world: &mut W,
    player: PlayerSlot,
    row: usize,
) -> bool {
    let mut free = world.largest_free_block();
    if world.player(player).model.detail.pending != 0 {
        let memory = world
            .players()
            .appearance
            .models
            .detail_models
            .get(row)
            .unwrap_or_else(|| panic!("detail_fits: the table has no row {row}"))
            .memory;
        free = free.wrapping_add(memory);
    }
    free >= 0x32001
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::Players;
    use crate::subsystems::camera::Cameras;
    use bt_render::animation::{PoseBuffers, PoseHandle};

    /// A world with one player in slot 0 and a settable pane drawn now; the services the tests
    /// do not reach stop the test.
    struct Probe {
        players: Players<Probe>,
        cameras: Cameras,
        pane: Option<usize>,
    }

    impl Probe {
        fn new() -> Self {
            let mut probe = Probe {
                players: Players::default(),
                cameras: Cameras::default(),
                pane: None,
            };
            probe.players.slots[0] = Some(Box::new(Player::new(PlayerSlot(0))));
            probe
        }

        fn model(&mut self) -> &mut crate::actors::player::appearance::model::PlayerModel {
            &mut self.player_mut(PlayerSlot(0)).model
        }
    }

    impl PoseBuffers for Probe {
        type Buffer = ();
        fn allocate_pose(&mut self) -> bt_render::animation::PoseHandle {
            unreachable!()
        }
        fn release_pose(&mut self, _: PoseHandle) {
            unreachable!()
        }
        fn pose_buffer(&mut self, _: PoseHandle) -> Self::Buffer {
            unreachable!()
        }
        fn reset_pose_to_identity(&mut self, _: Self::Buffer) {
            unreachable!()
        }
        fn blend_poses(&mut self, _: Self::Buffer, _: Self::Buffer, _: Self::Buffer, _: f32) {
            unreachable!()
        }
    }

    impl AnimationEvaluator for Probe {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    impl PlayersState for Probe {
        fn players(&self) -> &Players<Self> {
            &self.players
        }
        fn players_mut(&mut self) -> &mut Players<Self> {
            &mut self.players
        }
    }

    impl CameraState for Probe {
        fn cameras(&self) -> &Cameras {
            &self.cameras
        }
        fn cameras_mut(&mut self) -> &mut Cameras {
            &mut self.cameras
        }
    }

    impl ModelDrawServices for Probe {
        fn current_pane(&mut self) -> Option<usize> {
            self.pane
        }
        fn bind_view(&mut self, _: usize, _: Option<ViewHandle>) -> Option<ViewHandle> {
            unreachable!()
        }
        fn prepare_player_light(&mut self, _: PlayerSlot, _: i32) {
            unreachable!()
        }
        fn sphere_visible(&mut self, _: &Vec3, _: f32) -> bool {
            unreachable!()
        }
        fn set_draw_distance_scale(&mut self, _: f32) {
            unreachable!()
        }
        fn set_extra_rotation(&mut self, _: &Vec3) {
            unreachable!()
        }
        fn set_lod_level(&mut self, _: i16) {
            unreachable!()
        }
        fn draw_model_with_pivot(
            &mut self,
            _: &mut DisplayList,
            _: &Vec3,
            _: &Vec3,
            _: f32,
            _: Option<&Vec3>,
            _: Option<AssetRef>,
        ) -> bool {
            unreachable!()
        }
        fn step_stream(&mut self, _: i32) -> bool {
            unreachable!()
        }
        fn cancel_stream(&mut self, _: i32) {
            unreachable!()
        }
        fn largest_free_block(&mut self) -> i32 {
            unreachable!()
        }
        fn bone_matrices_handle(&mut self, _: Option<FrameworkBoneMatricesId>) -> u32 {
            unreachable!()
        }
        fn set_bone_matrices_handle(&mut self, _: u32) {
            unreachable!()
        }
        fn set_shadow_scale(&mut self, _: MarkerId, _: f32) {
            unreachable!()
        }
        fn set_shadow_enabled(&mut self, _: MarkerId, _: i32) {
            unreachable!()
        }
        fn first_person_pose(&mut self, _: PlayerSlot, _: i32) {
            unreachable!()
        }
        fn first_person_arms(&mut self, _: PlayerSlot) -> (Vec3, Vec3) {
            unreachable!()
        }
    }

    const SLOT: PlayerSlot = PlayerSlot(0);

    #[test]
    fn no_pane_is_minus_one() {
        assert_eq!(pane_number(None), -1);
        assert_eq!(pane_number(Some(3)), 3);
    }

    #[test]
    fn the_alpha_is_the_tints_with_the_tint_on_else_the_models() {
        let mut world = Probe::new();
        world.model().alpha = 200;
        world.model().tint = [0, 0, 0, 90];
        assert_eq!(model_alpha(&mut world, SLOT), 200);
        world.model().tint_enabled = 1;
        assert_eq!(model_alpha(&mut world, SLOT), 90);
    }

    #[test]
    fn the_invisibility_scales_the_alpha() {
        let mut world = Probe::new();
        world.model().alpha = 200;
        let player = world.player_mut(SLOT);
        player.switches.set(OptionalComponent::Invisibility, 1);
        player.invisibility.parts[0].alpha = 0.5;
        assert_eq!(model_alpha(&mut world, SLOT), 100);
    }

    #[test]
    #[should_panic(expected = "float-to-int conversion of 2.55e12 is out of range")]
    fn an_alpha_of_two_to_the_31_stops() {
        let mut world = Probe::new();
        world.model().alpha = 255;
        let player = world.player_mut(SLOT);
        player.switches.set(OptionalComponent::Invisibility, 1);
        player.invisibility.parts[0].alpha = 1.0e10;
        model_alpha(&mut world, SLOT);
    }

    #[test]
    fn the_dual_mode_is_culled_in_every_pane() {
        let mut world = Probe::new();
        world.model().secondary.draw_mode = DrawMode::DUAL;
        assert!(matches!(
            pane_draw(&mut world, SLOT, Some(2)),
            PaneDraw::Culled
        ));
    }

    #[test]
    fn the_first_persons_view_mode_zero_is_culled() {
        let mut world = Probe::new();
        world.model().secondary.draw_mode = DrawMode::FIRST_PERSON;
        world.model().view_mode = 0;
        assert!(matches!(
            pane_draw(&mut world, SLOT, None),
            PaneDraw::Culled
        ));
    }

    #[test]
    #[should_panic(expected = "pane_draw: the draw mode 0 leaves the pane's draw unset")]
    fn the_draw_mode_zero_leaves_the_draw_unset() {
        let mut world = Probe::new();
        world.model().secondary.draw_mode = DrawMode(0);
        pane_draw(&mut world, SLOT, None);
    }

    #[test]
    #[should_panic(expected = "pane_draw: the view mode 2 leaves the pane's draw unset")]
    fn the_view_mode_two_leaves_the_draw_unset() {
        let mut world = Probe::new();
        world.model().secondary.draw_mode = DrawMode::FIRST_PERSON_OPAQUE;
        world.model().view_mode = 2;
        pane_draw(&mut world, SLOT, None);
    }

    #[test]
    fn the_pre_draw_hooks_mark_the_model() {
        let mut world = Probe::new();
        mark_drawn(&mut world, SLOT);
        assert!(world.model().drawn && !world.model().points_filled);
        mark_drawn_with_points(&mut world, SLOT);
        assert!(world.model().points_filled);
    }
}
