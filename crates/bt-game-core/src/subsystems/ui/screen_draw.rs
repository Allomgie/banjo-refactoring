//! `subsystems::ui::screen_draw` (TU `fx/dialog.c`, overlay `fxdialog`, five functions): the dialog pictures, the
//! origin and the scale with which the zoombox (L3) and the infobar (U3) draw their frame model and their icon
//! sprites. Wave 4d, unit `l4/screen_text`, plan `plans/4d/l4/screen_text.md` F16 to F18.
//!
//! Original global: `B_80800290` (eight words, the overlay's .bss) is [`DialogPictures`] (the field
//! [`Hud::dialog_pictures`](crate::subsystems::ui::Hud::dialog_pictures)). Its words are the origin (+0x00, two
//! floats), the origin in quarter pixels (+0x08, two ints), the scale (+0x10) and the inverse scale (+0x14);
//! +0x18 and +0x1C are never touched and left out.
//!
//! **Equivalence decisions.**
//!
//! - \[G\] `fxdialog_entrypoint_0` resets the scale to 1 but leaves the inverse scale as it was: the model's
//!   translation ([`draw_dialog_model`]) uses the stale inverse until the next `set_scale`. Reproduced
//!   ([`DialogPictures::reset`]).
//! - \[E\] The model's draw takes the record's first three words as the position: the origin's two floats and the
//!   first quarter-pixel integer read as a float (the original passes the record's address). The port hands the
//!   three words over as floats ([`DialogPictures::position_words`]).
//! - \[E\] The original's display list is the first argument everywhere; the pose function (`func_801040D0`)
//!   takes it too, so the port's [`DialogDrawServices::model_pose`] does.
//!
//! The callees outside the TU are one method each of [`DialogDrawServices`] (the model pose and draw, the sprite
//! renderer, the asset cache); the vector builder `func_800EFA4C` is `Vec3::new` and runs for real.

use crate::subsystems::ui::UiState;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// The asset id of the frame model's texture set (`func_800D674C(0x9F1)`).
const FRAME_MODEL_ASSET: i32 = 0x9F1;
/// The bone the model's translation moves (`func_800DFFA0(pose, 0x2A, ...)`).
const FRAME_BONE: i32 = 0x2A;
/// The frame's width in model units per pixel (`0.041666667`, one twenty-fourth).
const WIDTH_TO_MODEL: f32 = 0.041_666_667;
/// The model's x offset in model units, subtracted from the scaled width.
const MODEL_X_MARGIN: f32 = 2.0;
/// The model's fixed offset on screen (the second of the two floats the draw gets).
const MODEL_OFFSET_Y: f32 = -24.0;
/// A quarter turn in degrees.
const QUARTER_TURN: f32 = 90.0;
/// The sprite's pixels per quarter-pixel step.
const SPRITE_STEP: f32 = 4.0;

/// T3 \[fixed\]. The origin and scale of the dialog pictures (`B_80800290`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[doc(alias = "B_80800290_fxdialog")]
pub struct DialogPictures {
    /// The origin in pixels (+0x00).
    pub origin: [f32; 2],
    /// The origin in quarter pixels, `x << 2` and `y << 2` (+0x08).
    pub origin_quarter: [i32; 2],
    /// The scale (+0x10), always above 0 once set.
    pub scale: f32,
    /// One over the scale (+0x14).
    pub inverse_scale: f32,
}

impl Default for DialogPictures {
    /// The zeroed .bss before the first reset.
    fn default() -> Self {
        DialogPictures {
            origin: [0.0; 2],
            origin_quarter: [0; 2],
            scale: 0.0,
            inverse_scale: 0.0,
        }
    }
}

impl DialogPictures {
    /// F16. Sets the origin to 0 and the scale to 1; the inverse scale is left as it was (\[G\], see the module
    /// doc).
    #[doc(alias = "fxdialog_entrypoint_0")]
    #[doc(alias = "_fxdialog_entrypoint_0")]
    pub fn reset(&mut self) {
        self.origin_quarter = [0, 0];
        self.scale = 1.0;
        self.origin = [0.0, 0.0];
    }

    /// F16. Stores the origin: in pixels as floats and in quarter pixels as `x << 2`, `y << 2`.
    #[doc(alias = "fxdialog_entrypoint_1")]
    #[doc(alias = "_fxdialog_entrypoint_1")]
    pub fn set_origin(&mut self, x: i32, y: i32) {
        self.origin_quarter = [x << 2, y << 2];
        self.origin = [x as f32, y as f32];
    }

    /// F16. Stores the scale and its inverse; a scale of 0 or less (and NaN) changes nothing.
    #[doc(alias = "fxdialog_entrypoint_2")]
    #[doc(alias = "_fxdialog_entrypoint_2")]
    pub fn set_scale(&mut self, scale: f32) {
        if scale > 0.0 {
            self.scale = scale;
            self.inverse_scale = 1.0 / scale;
        }
    }

    /// The first three words of the record as the model's draw reads them: the origin's two floats and the
    /// first quarter-pixel integer's bits as a float (\[E\], see the module doc).
    pub fn position_words(&self) -> [f32; 3] {
        [
            self.origin[0],
            self.origin[1],
            f32::from_bits(self.origin_quarter[0].cast_unsigned()),
        ]
    }
}

/// The model pose a display list gets (`func_801040D0`'s result, an opaque handle).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DialogPose(pub i32);

/// The callees of the dialog pictures that lie outside the TU, one method each (the model, the sprite renderer
/// and the asset cache; the bodies belong to `bt_render` and `bt_assets`).
pub trait DialogDrawServices {
    /// `func_801040D0`: the model pose of the display list's model.
    fn model_pose(&mut self, gfx: &mut DisplayList) -> DialogPose;
    /// `func_800DFFA0`: sets a bone's translation in the pose.
    fn set_bone_translation(&mut self, pose: DialogPose, bone: i32, translation: &Vec3);
    /// `func_800DF41C`: applies the pose.
    fn apply_pose(&mut self, pose: DialogPose);
    /// `func_800DF410`: sets the model's alpha.
    fn set_model_alpha(&mut self, alpha: i32);
    /// `func_800D674C`: the asset cache's handle of an asset id.
    fn cached_asset(&mut self, id: i32) -> i32;
    /// `func_800DF944`: draws the model at the three position words with a yaw in degrees, a scale, a screen
    /// offset and a flag word.
    #[allow(clippy::too_many_arguments)]
    fn draw_model(
        &mut self,
        gfx: &mut DisplayList,
        position: [f32; 3],
        yaw: f32,
        scale: f32,
        offset: [f32; 2],
        flag: i32,
        asset: i32,
    );
    /// `func_800E2554`: sets the sprite renderer's scale (x negative for a mirrored sprite).
    fn set_sprite_scale(&mut self, x: f32, y: f32);
    /// `func_800E257C`: sets the sprite renderer's alpha.
    fn set_sprite_alpha(&mut self, alpha: i32);
    /// `func_800E30E0`: draws a sprite's frame at a position in quarter pixels.
    fn draw_sprite_frame(
        &mut self,
        gfx: &mut DisplayList,
        asset: i32,
        frame: i32,
        position: [i32; 2],
    );
}

/// What the dialog pictures' draws need of a world.
pub trait DialogPictureBounds: UiState + DialogDrawServices {}

impl<W: UiState + DialogDrawServices> DialogPictureBounds for W {}

/// F17. Draws the dialog's frame model: the pose of the display list gets its bone 0x2A moved by the width (in
/// model units, scaled by the stale-able inverse scale) less two, the model's alpha is set, and the model is drawn
/// at the dialog origin, turned by `turns` quarter turns, with the scale.
#[doc(alias = "fxdialog_entrypoint_3")]
#[doc(alias = "_fxdialog_entrypoint_3")]
pub fn draw_dialog_model<W: DialogPictureBounds>(
    world: &mut W,
    gfx: &mut DisplayList,
    width: f32,
    turns: i32,
    alpha: i32,
) {
    let pictures = world.hud().dialog_pictures;
    let pose = world.model_pose(gfx);
    let offset = [0.0, MODEL_OFFSET_Y];
    let translation = Vec3::new(
        width * WIDTH_TO_MODEL * pictures.inverse_scale - MODEL_X_MARGIN,
        0.0,
        0.0,
    );
    world.set_bone_translation(pose, FRAME_BONE, &translation);
    world.apply_pose(pose);
    world.set_model_alpha(alpha);
    let asset = world.cached_asset(FRAME_MODEL_ASSET);
    world.draw_model(
        gfx,
        pictures.position_words(),
        turns as f32 * QUARTER_TURN,
        pictures.scale,
        offset,
        0,
        asset,
    );
}

/// F18. Draws a dialog sprite's frame at an offset (in pixels) from the origin, scaled by the dialog scale and
/// mirrored on demand (the x scale negative).
#[doc(alias = "fxdialog_entrypoint_4")]
#[doc(alias = "_fxdialog_entrypoint_4")]
#[allow(clippy::too_many_arguments)]
pub fn draw_dialog_sprite<W: DialogPictureBounds>(
    world: &mut W,
    gfx: &mut DisplayList,
    sprite: i32,
    frame: i32,
    dx: f32,
    dy: f32,
    alpha: i32,
    flip: bool,
) {
    let pictures = world.hud().dialog_pictures;
    let scale_x = if flip {
        -pictures.scale
    } else {
        pictures.scale
    };
    let scale_y = pictures.scale;
    world.set_sprite_scale(scale_x, scale_y);
    world.set_sprite_alpha(alpha);
    let position = [
        truncate_to_i32(pictures.origin_quarter[0] as f32 + dx * SPRITE_STEP * scale_x),
        truncate_to_i32(pictures.origin_quarter[1] as f32 + dy * SPRITE_STEP * scale_y),
    ];
    let asset = world.cached_asset(sprite);
    world.draw_sprite_frame(gfx, asset, frame, position);
}

#[cfg(test)]
mod tests;
