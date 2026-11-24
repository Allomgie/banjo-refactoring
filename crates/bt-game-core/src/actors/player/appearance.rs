//! Model, animation, eyes and blinking, and bone lookups.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player::appearance` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

pub mod animation;
pub mod backpack;
pub mod bone_overrides;
pub mod face;
pub mod invisibility;
pub mod model;
pub mod model_draw;
pub mod squash;
pub mod wobble;

use crate::actors::player::PlayerSlot;
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// S1. Group 5's field of `Players` (4c: "a group adds a field of its own
/// struct"): the appearance's ROM tables, loaded at run time, and the one
/// word of state outside the player.
#[derive(Clone, Debug, Default)]
pub struct AppearanceData {
    /// `D_80117DD0` and the preload's tables (`model`).
    pub models: model::ModelTables,
    /// The blink sequences (`face`).
    pub blinks: face::BlinkTables,
    /// `D_80119250`, `D_80119254` (`face`): the parts of the models 0x988 and 0x98D by pane.
    pub pane_parts: face::PaneParts,
    /// `D_80117E90`, `D_80117E9C` (`bone_overrides`).
    pub bone_defaults: bone_overrides::BoneOverrideDefaults,
    /// The spring-back's sounds (`squash`).
    pub squash_sounds: squash::SquashSounds,
    /// `D_80126CD0`: the bottles bonus's cheat word (`animation`), never written
    /// by the game; it starts at 0 (Q-4c5-11).
    pub bottles_bonus: i32,
}

/// F11. `player::appearance`.
pub trait AppearanceWorld {
    /// `func_800921E0` and its wrappers `func_80092C00` (1), `func_80092C24` (2), `func_80092D9C` (3), `func_80092DC0` (4), `func_80092E5C` (5), `func_80092C48` (7), `func_80092E08` (9), `func_80092E2C` (10). A point of the player's model, by its number.
    fn model_point(&mut self, player: PlayerSlot, point: i32) -> Vec3;
    /// `func_80092D44`. The middle between the points 4 and 3.
    fn model_mid_point(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_80092CDC`. Where a bone of the model is.
    fn bone_position(&mut self, player: PlayerSlot, bone: i32) -> Vec3;
    /// `func_80092258`. The model's alpha, 0 to 255, with the invisibility's fade.
    fn model_alpha(&mut self, player: PlayerSlot) -> i32;
    /// `func_80092778`. Loads the model and the animation set of the player's transformation.
    fn reload_model(&mut self, player: PlayerSlot);
    /// `func_80092444`. Draws the model.
    fn draw_model(&mut self, player: PlayerSlot, list: &mut DisplayList);
    /// `func_800A0CF4` (outside the player). Sets the expression.
    fn set_expression(&mut self, player: PlayerSlot, expression: i32);
    /// `_bapackctrl_entrypoint_5`. Sets how the backpack hangs (0 to 5).
    fn set_backpack_pose(&mut self, player: PlayerSlot, mode: u32);
    /// `_bainvisible_entrypoint_5`. Makes the player invisible for a time.
    fn make_invisible(&mut self, player: PlayerSlot, time: f32);
    /// `_basquash_entrypoint_3`. Starts a squash of a kind.
    fn squash(&mut self, player: PlayerSlot, kind: i32);
    /// The heading the player's appearance forces, `None` when it forces
    /// none: `func_80092BC4` (4c's `PlayerModel::yaw_override_on`) tested,
    /// then `func_80092BD0` (`yaw_override`), both through the player's record
    /// (`func_800F53D0`). `g3/dynamic.md` F21 (`player_back_yaw`).
    fn appearance_heading(&mut self, slot: PlayerSlot) -> Option<f32>;
    /// Switches the camera's hold on the player's appearance on or off:
    /// `func_80093700` of the player's record (`func_800F53D0`), with 1 or 0.
    /// `g3/dynamic.md` F12 (`set_player_control`). 4c's plans do not name it.
    fn set_appearance_camera_switch(&mut self, slot: PlayerSlot, on: bool);
}
