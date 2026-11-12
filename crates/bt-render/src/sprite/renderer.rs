//! The sprite renderer: the settings of the next sprite draw, and the
//! functions that draw billboards in the world and sprites on the screen
//! (`core2/1EBB4F0.c`, all 39 functions).
//!
//! # What the original does
//!
//! A sprite asset has frames, each a display list that draws a quad with the
//! frame's texture (`bt_render::sprite::frame_texture` is the other way to
//! put a frame's texture to use). The renderer draws such a frame by pointing
//! the RSP's segments 1 and 2 at the sprite's vertex data and pixels and
//! calling the frame's list, between a matrix that places the quad and the
//! pop of it. What the draw looks like comes from a global block of the
//! *current settings* (`D_8012D470`): the size override, the scales, the
//! primitive and environment colours, the alpha, the combine mode, the roll,
//! the draw distance and so on. The callers set what they want with the
//! setters and draw; every draw ends by resetting the block to its defaults
//! (`func_800E23A4`), except in a *batch*, where the setters are kept for
//! several draws of one sprite and the batch's end resets.
//!
//! There are two families:
//!
//! * **Billboards in the world** (`func_800E2AA4`, `func_800E2C54`, and
//!   the batched `func_800E2594`, `func_800E2720`, `func_800E28A4`,
//!   `func_800E2A14`): the position is a point of the world; the sprite is
//!   culled by distance (and by size, far away) and fades near the limit;
//!   the quad faces the camera (the camera's rotation is the base of the
//!   matrix) or has a rotation of its own.
//! * **Sprites on the screen** (`func_800E2E48`, `func_800E30E0`, and the
//!   batched `func_800E3220`, `func_800E32CC`, `func_800E35E0`,
//!   `func_800E368C`): the position is in pixels of the 640 by 480 screen
//!   whose origin is the top left corner; an orthographic projection is
//!   loaded for the draw and the view's projection comes back afterwards.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800E1C00` | [`SpriteRenderer::cull_by_distance`] |
//! | `func_800E1DF4` | [`SpriteRenderer::write_render_state`] |
//! | `func_800E204C` | [`SpriteRenderer::scale_to_size`] |
//! | `func_800E2180` | [`SpriteRenderer::call_frame`] |
//! | `func_800E2260` | [`SpriteRenderer::unscale`] |
//! | `func_800E22F0` | [`SpriteRenderer::finish_draw`] |
//! | `func_800E23A4` | [`SpriteRenderer::reset`] |
//! | `func_800E2434` | [`SpriteRenderer::set_blend_alpha`] |
//! | `func_800E2440` | [`SpriteRenderer::set_environment_color`] |
//! | `func_800E2478` | [`SpriteRenderer::set_grey`] |
//! | `func_800E249C` | [`SpriteRenderer::set_draw_distance`] |
//! | `func_800E24A8` | [`SpriteRenderer::set_depth`] |
//! | `func_800E24B4` | [`SpriteRenderer::set_dither`] |
//! | `func_800E24C0` | [`SpriteRenderer::set_fade_enabled`] |
//! | `func_800E24CC` | [`SpriteRenderer::set_adjust_aspect`] |
//! | `func_800E24D8` | [`SpriteRenderer::set_keep_small`] |
//! | `func_800E24E4` | [`SpriteRenderer::set_callback`] |
//! | `func_800E24F8` | [`SpriteRenderer::set_primitive_color`] |
//! | `func_800E2530` | [`SpriteRenderer::set_roll`] |
//! | `func_800E253C` | [`SpriteRenderer::set_scale`] |
//! | `func_800E2554` | [`SpriteRenderer::set_scales`] |
//! | `func_800E2568` | [`SpriteRenderer::set_size`] |
//! | `func_800E257C` | [`SpriteRenderer::set_alpha`] |
//! | `func_800E2588` | [`SpriteRenderer::set_combine_mode`] |
//! | `func_800E2594` | [`SpriteRenderer::begin_batch`] |
//! | `func_800E2630` | [`SpriteRenderer::draw_batched_frame`] |
//! | `func_800E2720` | [`SpriteRenderer::draw_batched_billboard`] |
//! | `func_800E28A4` | [`SpriteRenderer::draw_batched_rotated`] |
//! | `func_800E2A14` | [`SpriteRenderer::end_batch`] |
//! | `func_800E2A3C` | [`SpriteRenderer::draw_frame_here`] |
//! | `func_800E2AA4` | [`SpriteRenderer::draw_billboard`] |
//! | `func_800E2C54` | [`SpriteRenderer::draw_rotated`] |
//! | `func_800E2DF0` | [`SpriteRenderer::adjusted_scale_x`] |
//! | `func_800E2E48` | [`SpriteRenderer::draw_screen_sprite`] |
//! | `func_800E30E0` | [`SpriteRenderer::draw_screen_sprite_centered`] |
//! | `func_800E3220` | [`SpriteRenderer::begin_screen_batch`] |
//! | `func_800E32CC` | [`SpriteRenderer::draw_batched_screen_frame`] |
//! | `func_800E35E0` | [`SpriteRenderer::draw_batched_screen_frame_centered`] |
//! | `func_800E368C` | [`SpriteRenderer::end_screen_batch`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_8012D470` (0x88 bytes) | [`SpriteRenderer`], passed in |
//! | `D_8012D4F0` | [`SpriteRenderer::batch_sprite`] |
//! | `D_8012D4F4` | [`SpriteRenderer::screen_batch_sprite`] |
//! | `D_8012D4A8` | [`SpriteRenderer::scale_matrix`] |
//! | `D_801231B0` | [`StaticData::SpriteSetup`] |
//!
//! # Equivalence decisions
//!
//! * **The settings are a struct, passed in.** The setters are its methods;
//!   a draw takes the struct and resets it.
//! * **Collaborators.** The frame's display list and matrices, the matrix
//!   stack and the current view are arguments; the matrices go through
//!   [`SpriteMatrices`] (the frame's pool); the 2D draws load the
//!   projection through the camera's [`ViewContext`]; the aspect ratio of the
//!   current pane is asked of the [`SpriteEnvironment`] (the original's
//!   `func_800A89F8` and `func_800A8AF0`, `bt_render::gfx::split_screen`).
//! * **Names from what the fields do.** `unk_1F` is the colour dither
//!   ([`SpriteRenderer::dither`], the render state turns it off when it is 0 and
//!   restores it at the end), `unk_21` keeps small far sprites from being
//!   culled ([`SpriteRenderer::keep_small`]), `unk_80` and `image` of the
//!   decomp's views are the batch's sprites.
//! * **`func_800E1DF4` and the render mode.** The words the original writes
//!   are the commands of `gbi.h`: the colour dither, the primitive and
//!   environment colours, the geometry mode, the render mode of the combine
//!   mode and, with a blend alpha, the alpha compare and the blend colour.
//!   The combine mode 3 sets the blend alpha to 0x80 as a side effect; the
//!   function writes it into the settings.
//! * **The position of a billboard** is copied into the matrix as it is:
//!   `func_800E1C00` stores the *world* position into its output (the decomp
//!   calls the output `view_pos`; the offset from the camera that the depth
//!   function writes there is overwritten by a copy of the position, D
//!   finding). The port's cull therefore has no output: the draws place the
//!   matrix at the position they were given, and the oracle's adapter
//!   writes the copy.
//! * **The flags and the combine mode stay bytes.** The setters store the
//!   low byte of their argument and the reset writes 255 for the dither, so
//!   a flag is any byte, read as "not 0" ([`SpriteRenderer::dithers`],
//!   [`SpriteRenderer::keeps_small`], [`SpriteRenderer::fades`],
//!   [`SpriteRenderer::adjusts_aspect`]); the combine mode is any byte, of
//!   which the render state reads a [`SpriteBlend`] (decision D23 of the
//!   wave-3 rework).
//! * **K&R calls.** `func_800E3220` calls `func_800E1DF4` without arguments;
//!   the registers still hold its own (the list and the sprite), which is what
//!   the port passes (D finding). Several setters are declared `int` or
//!   `long` and return nothing.
//! * **The callback** of `func_800E24E4` is called through a pointer in
//!   `func_800E1C00`: the port holds an `Option<SpriteCallback>`, a function
//!   that gets the settings and the argument. The oracle cannot call a pointer
//!   from a case word, so its cases keep the callback empty \[A\].
//! * **Matrices.** Every matrix the original converts and writes
//!   (`mlMtxApply`, `guMtxF2L`) is one slot of the frame's pool; a command
//!   that loads it names the slot ([`MatrixSlot::address`]).
//! * **A batch without a sprite.** The batched draws read the batch's sprite
//!   pointer, which is NULL before `func_800E2594`; the port panics there.
//!
//! # Findings
//!
//! See `reports/porting/bt_render/sprite.md`.

use bt_core::math::color::Rgba8;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::matrix::{self, Mat4};
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::vec3::Vec3;

use crate::camera::aspect::WidescreenSetting;
use crate::camera::current::{MatrixPool, MatrixSlot, ViewContext};
use crate::camera::view::{DEFAULT_ASPECT, View};
use crate::gfx::display_list::{
    Address, AlphaCompare, Command, DisplayList, GeometryMode, MatrixOperation, MatrixTarget,
    RenderMode, Segment, StaticData,
};
use crate::gfx::frame::restore_face_culling;
use crate::gfx::modes::{Blend, ColorDither, CoverageMode, DepthMode};

use bt_assets::texture::SpriteHeader;

use super::SpriteAsset;

/// The settings the callback gets: the callback is set by the caller of a
/// draw and runs inside the cull of the sprite, before the draw is set up.
pub type SpriteCallback = fn(&mut SpriteRenderer, i32);

/// The frame's pool of fixed-point matrices, which the sprite draws fill: the
/// camera's [`MatrixPool`] and the conversion of a float matrix that the
/// original makes with libultra's `guMtxF2L`.
pub trait SpriteMatrices: MatrixPool {
    /// Converts `matrix` to fixed point and takes the next place of the pool
    /// for it (`guMtxF2L` into the pool's cursor).
    fn write_matrix(&mut self, matrix: &Mat4) -> MatrixSlot;
}

/// What the sprite renderer asks the rest of the game for: the pane the
/// game draws for and its aspect ratio (`bt_render::gfx::split_screen`).
pub trait SpriteEnvironment {
    /// The index of the current pane (the original's `func_800A89F8`).
    fn current_pane(&mut self) -> i32;
    /// The aspect ratio of a pane (the original's `func_800A8AF0`).
    fn aspect_ratio(&mut self, pane: i32) -> f32;
}

/// Where a draw writes to: the frame's display list and matrix pool, and the
/// matrix stack the matrices are built on.
pub struct DrawTarget<'a, M: SpriteMatrices> {
    /// The frame's display list.
    pub list: &'a mut DisplayList,
    /// The frame's matrices.
    pub matrices: &'a mut M,
    /// The matrix stack.
    pub stack: &'a mut MatrixStack,
}

/// Half the width of the orthographic projection of the 2D draws (the
/// screen's origin is its top left corner, so a position is moved by this
/// much in x and flipped around [`SCREEN_ORIGIN_Y`] in y). It is the half
/// width that [`ViewContext::load_orthographic`] gives the projection, as an
/// integer: the original subtracts it from the integer position.
const SCREEN_ORIGIN_X: i32 = 0x260;
/// Half the height of the orthographic projection, see [`SCREEN_ORIGIN_X`].
const SCREEN_ORIGIN_Y: i32 = 0x1C8;
/// The depth of a sprite of the batched screen draw.
const SCREEN_BATCH_DEPTH: f32 = -10.0;
/// The draw distance of the defaults.
pub const DEFAULT_DRAW_DISTANCE: i32 = 20000;
/// The distance in front of the draw distance over which a sprite fades out.
const FADE_DISTANCE: f32 = 500.0;
/// The draw distance for which small far sprites are not drawn.
const SMALL_CULL_DISTANCE: i32 = 0x4E20;
/// The aspect ratio of the screen the sprites are made for: 4 to 3, as a
/// new view's.
const STANDARD_ASPECT: f32 = DEFAULT_ASPECT;
/// The panic message of a batched draw outside a batch.
const BATCH_OPEN: &str = "a batch is open: the original reads the sprite of its batch";
/// The panic message of a batched screen draw outside a screen batch.
const SCREEN_BATCH_OPEN: &str =
    "a screen batch is open: the original reads the sprite of its batch";

/// The current settings of the sprite renderer (`D_8012D470`).
#[derive(Debug, Clone)]
pub struct SpriteRenderer {
    /// The width to draw the sprite at (+0); 0 is the sprite's own.
    pub width: i16,
    /// The height to draw the sprite at (+2); 0 is the sprite's own.
    pub height: i16,
    /// The environment colour, three channels (+4).
    pub env_color: [i32; 3],
    /// The primitive colour, three channels (+0x10).
    pub prim_color: [i32; 3],
    /// The alpha (+0x1C).
    pub alpha: i16,
    /// The combine mode (+0x1E), the byte the render state reads a
    /// [`SpriteBlend`] in: 1 to 5 choose a render mode that writes the depth
    /// buffer in different ways, every other byte the default.
    pub combine_mode: u8,
    /// The colour dither (+0x1F), a flag byte ([`SpriteRenderer::dithers`]):
    /// the render state turns the dither off while this is 0.
    pub dither: u8,
    /// The blend alpha (+0x20): if not 0, an alpha test and a blend colour
    /// of this alpha are set.
    pub blend_alpha: u8,
    /// Whether small far sprites are drawn too (+0x21), a flag byte
    /// ([`SpriteRenderer::keeps_small`]).
    pub keep_small: u8,
    /// Whether a sprite near the draw distance fades out (+0x22), a flag
    /// byte ([`SpriteRenderer::fades`]).
    pub fade_enabled: u8,
    /// Whether the horizontal scale is corrected for the pane's aspect
    /// ratio (+0x23), a flag byte ([`SpriteRenderer::adjusts_aspect`]).
    pub adjust_aspect: u8,
    /// The distance beyond which sprites are not drawn (+0x24).
    pub draw_distance: i32,
    /// The roll of the quad, in degrees (+0x28).
    pub roll: f32,
    /// The horizontal scale (+0x2C).
    pub scale_x: f32,
    /// The vertical scale (+0x30).
    pub scale_y: f32,
    /// The depth of a screen sprite (+0x34).
    pub depth: f32,
    /// The scale matrix of the last resized draw (`D_8012D4A8`, +0x38).
    pub scale_matrix: Mat4,
    /// The function the cull calls before the draw (+0x78).
    pub callback: Option<SpriteCallback>,
    /// The callback's argument (+0x7C).
    pub callback_argument: i32,
    /// The sprite of the batch in the world (+0x80), if one is open.
    pub batch_sprite: Option<SpriteAsset>,
    /// The sprite of the batch on the screen (+0x84), if one is open.
    pub screen_batch_sprite: Option<SpriteAsset>,
}

impl SpriteRenderer {
    /// A block of zeros (the original's bss before the first reset).
    pub fn zeroed() -> SpriteRenderer {
        SpriteRenderer {
            width: 0,
            height: 0,
            env_color: [0; 3],
            prim_color: [0; 3],
            alpha: 0,
            combine_mode: 0,
            dither: 0,
            blend_alpha: 0,
            keep_small: 0,
            fade_enabled: 0,
            adjust_aspect: 0,
            draw_distance: 0,
            roll: 0.0,
            scale_x: 0.0,
            scale_y: 0.0,
            depth: 0.0,
            scale_matrix: Mat4::default(),
            callback: None,
            callback_argument: 0,
            batch_sprite: None,
            screen_batch_sprite: None,
        }
    }

    /// The defaults: no size override, black environment, white and
    /// opaque, combine mode 0, a draw distance of 20000, no callback, no
    /// roll, scale 1 and depth -10 (`func_800E23A4`). The scale matrix and
    /// the batches stay.
    #[doc(alias = "func_800E23A4")]
    pub fn reset(&mut self) {
        self.width = 0;
        self.height = 0;
        self.env_color = [0; 3];
        self.combine_mode = 0;
        self.keep_small = 0;
        self.blend_alpha = 0;
        self.fade_enabled = 0;
        self.adjust_aspect = 0;
        self.alpha = 255;
        self.dither = 255;
        self.prim_color = [i32::from(self.alpha); 3];
        self.callback = None;
        self.callback_argument = 0;
        self.draw_distance = DEFAULT_DRAW_DISTANCE;
        self.roll = 0.0;
        self.scale_x = 1.0;
        self.scale_y = 1.0;
        self.depth = -10.0;
    }

    /// Sets the blend alpha, the low byte of `value` (`func_800E2434`).
    #[doc(alias = "func_800E2434")]
    pub fn set_blend_alpha(&mut self, value: u32) {
        self.blend_alpha = value as u8;
    }

    /// Sets the environment colour (`func_800E2440`).
    #[doc(alias = "func_800E2440")]
    pub fn set_environment_color(&mut self, r: i32, g: i32, b: i32) {
        self.env_color = [r, g, b];
    }

    /// Sets the primitive colour to a grey (`func_800E2478`).
    #[doc(alias = "func_800E2478")]
    pub fn set_grey(&mut self, value: i32) {
        self.set_primitive_color(value, value, value);
    }

    /// Sets the draw distance (`func_800E249C`).
    #[doc(alias = "func_800E249C")]
    pub fn set_draw_distance(&mut self, distance: i32) {
        self.draw_distance = distance;
    }

    /// Sets the depth of a screen sprite (`func_800E24A8`).
    #[doc(alias = "func_800E24A8")]
    pub fn set_depth(&mut self, depth: f32) {
        self.depth = depth;
    }

    /// Sets the colour dither flag, the low byte of `value`
    /// (`func_800E24B4`).
    #[doc(alias = "func_800E24B4")]
    pub fn set_dither(&mut self, value: u32) {
        self.dither = value as u8;
    }

    /// Sets the fade flag, the low byte of `value` (`func_800E24C0`).
    #[doc(alias = "func_800E24C0")]
    pub fn set_fade_enabled(&mut self, value: u32) {
        self.fade_enabled = value as u8;
    }

    /// Sets the aspect correction flag, the low byte of `value`
    /// (`func_800E24CC`).
    #[doc(alias = "func_800E24CC")]
    pub fn set_adjust_aspect(&mut self, value: u32) {
        self.adjust_aspect = value as u8;
    }

    /// Sets the flag that keeps small far sprites, the low byte of `value`
    /// (`func_800E24D8`).
    #[doc(alias = "func_800E24D8")]
    pub fn set_keep_small(&mut self, value: u32) {
        self.keep_small = value as u8;
    }

    /// Sets the callback and its argument (`func_800E24E4`).
    #[doc(alias = "func_800E24E4")]
    pub fn set_callback(&mut self, callback: Option<SpriteCallback>, argument: i32) {
        self.callback = callback;
        self.callback_argument = argument;
    }

    /// Sets the primitive colour (`func_800E24F8`).
    #[doc(alias = "func_800E24F8")]
    pub fn set_primitive_color(&mut self, r: i32, g: i32, b: i32) {
        self.prim_color = [r, g, b];
    }

    /// Sets the roll in degrees (`func_800E2530`).
    #[doc(alias = "func_800E2530")]
    pub fn set_roll(&mut self, roll: f32) {
        self.roll = roll;
    }

    /// Sets both scales (`func_800E253C`).
    #[doc(alias = "func_800E253C")]
    pub fn set_scale(&mut self, scale: f32) {
        self.scale_y = scale;
        self.scale_x = scale;
    }

    /// Sets the horizontal and the vertical scale (`func_800E2554`).
    #[doc(alias = "func_800E2554")]
    pub fn set_scales(&mut self, scale_x: f32, scale_y: f32) {
        self.scale_x = scale_x;
        self.scale_y = scale_y;
    }

    /// Sets the size to draw at, the low 16 bits of each (`func_800E2568`).
    #[doc(alias = "func_800E2568")]
    pub fn set_size(&mut self, width: i32, height: i32) {
        self.width = width as i16;
        self.height = height as i16;
    }

    /// Sets the alpha, the low 16 bits of `alpha` (`func_800E257C`).
    #[doc(alias = "func_800E257C")]
    pub fn set_alpha(&mut self, alpha: i32) {
        self.alpha = alpha as i16;
    }

    /// Sets the combine mode, the low byte of `mode` (`func_800E2588`).
    #[doc(alias = "func_800E2588")]
    pub fn set_combine_mode(&mut self, mode: u32) {
        self.combine_mode = mode as u8;
    }

    /// Whether the colour dither stays on during a draw: the byte is not 0.
    pub fn dithers(&self) -> bool {
        self.dither != 0
    }

    /// Whether small far sprites are drawn too: the byte is not 0.
    pub fn keeps_small(&self) -> bool {
        self.keep_small != 0
    }

    /// Whether a sprite near the draw distance fades out: the byte is not 0.
    pub fn fades(&self) -> bool {
        self.fade_enabled != 0
    }

    /// Whether the horizontal scale is corrected for the pane's aspect
    /// ratio: the byte is not 0.
    pub fn adjusts_aspect(&self) -> bool {
        self.adjust_aspect != 0
    }

    /// The horizontal scale, corrected for the pane's aspect ratio if the
    /// settings ask for it (`func_800E2DF0`).
    #[doc(alias = "func_800E2DF0")]
    pub fn adjusted_scale_x(&self, environment: &mut impl SpriteEnvironment) -> f32 {
        let mut scale_x = self.scale_x;
        if self.adjusts_aspect() {
            let pane = environment.current_pane();
            scale_x *= STANDARD_ASPECT / environment.aspect_ratio(pane);
        }
        scale_x
    }

    /// Decides whether a sprite at `position` is drawn (`func_800E1C00`):
    /// false if the sprite is behind the camera or beyond the draw distance,
    /// or small and far (only with the default distance of 0x4E20 and unless
    /// [`SpriteRenderer::keeps_small`]). Calls the callback if there is one
    /// and no batch is open, and fades the alpha of a sprite within 500 units
    /// of the limit if the settings ask for it.
    ///
    /// The original also copies `position` into an output vector, in every
    /// case; the draws place the sprite at `position` itself (see the module
    /// doc).
    #[doc(alias = "func_800E1C00")]
    pub fn cull_by_distance(
        &mut self,
        view: &View,
        sprite: &SpriteAsset,
        position: &Vec3,
        scale_x: f32,
        scale_y: f32,
    ) -> bool {
        self.cull(
            view,
            || sprite.header().icon_size(),
            position,
            scale_x,
            scale_y,
        )
    }

    /// The body of [`SpriteRenderer::cull_by_distance`]: `icon_size` reads
    /// the sprite's icon size, which only the test of small far sprites
    /// needs.
    fn cull(
        &mut self,
        view: &View,
        icon_size: impl FnOnce() -> (i32, i32),
        position: &Vec3,
        scale_x: f32,
        scale_y: f32,
    ) -> bool {
        let max_distance = self.draw_distance as f32 * view.scale();
        let (_, distance) = view.depth_of(position);
        if distance < 0.0 || max_distance < distance {
            return false;
        }
        if !self.keeps_small() && self.draw_distance == SMALL_CULL_DISTANCE {
            let (icon_width, icon_height) = icon_size();
            let mut size = icon_width as f32 * scale_x;
            let height = icon_height as f32 * scale_y;
            if size < height {
                size = height;
            }
            if max_distance * 0.15_f32 < distance && size / distance < 0.1_f32 {
                return false;
            }
        }
        if self.batch_sprite.is_none()
            && let Some(callback) = self.callback
        {
            callback(self, self.callback_argument);
        }
        if self.fades() {
            let fade_start = max_distance - FADE_DISTANCE;
            if fade_start < distance {
                let factor = truncate_to_i32(
                    (1.0_f32 - (distance - fade_start) / FADE_DISTANCE) * 256.0_f32,
                );
                self.alpha = (i32::from(self.alpha).wrapping_mul(factor) / 256) as i16;
            }
        }
        true
    }

    /// Writes the commands that set the RSP and RDP up for a sprite: the
    /// setup list, the dither (turned off if the settings say so), the
    /// primitive and environment colours, the render mode of the combine mode
    /// ([`SpriteBlend`], with the depth buffer for the modes 1 to 4) and, with
    /// a blend alpha, the alpha test and the blend colour (`func_800E1DF4`).
    /// The combine mode 3 sets the blend alpha to 0x80.
    #[doc(alias = "func_800E1DF4")]
    pub fn write_render_state(&mut self, list: &mut DisplayList) {
        list.push(Command::CallList(Address::Static(StaticData::SpriteSetup)));
        if !self.dithers() {
            list.push(Command::SetColorDither(ColorDither::Disabled));
        }
        list.push(self.prim_color_command());
        list.push(Command::SetEnvColor(Rgba8::new(
            self.env_color[0] as u8,
            self.env_color[1] as u8,
            self.env_color[2] as u8,
            0xFF,
        )));
        let blend = SpriteBlend::of(self.combine_mode);
        if blend.uses_depth() {
            list.push(Command::GeometryMode {
                clear: GeometryMode::NONE,
                set: GeometryMode::Z_BUFFER,
            });
        }
        if blend == SpriteBlend::DepthAlphaTest {
            self.blend_alpha = 0x80;
        }
        list.push(Command::SetRenderMode(blend.render_mode()));
        if self.blend_alpha != 0 {
            list.push(Command::SetAlphaCompare(AlphaCompare::Threshold));
            list.push(Command::SetBlendColor(Rgba8::new(
                0,
                0,
                0,
                self.blend_alpha,
            )));
        }
    }

    /// The command that sets the primitive colour of the settings, with
    /// their alpha.
    fn prim_color_command(&self) -> Command {
        Command::SetPrimColor {
            min_level: 0,
            lod_fraction: 0,
            color: Rgba8::new(
                self.prim_color[0] as u8,
                self.prim_color[1] as u8,
                self.prim_color[2] as u8,
                self.alpha as u8,
            ),
        }
    }

    /// The alpha of a batched draw: if it is not the alpha of the settings,
    /// the settings take it and the primitive colour is set again.
    fn update_alpha(&mut self, list: &mut DisplayList, alpha: i32) {
        if alpha != i32::from(self.alpha) {
            self.alpha = alpha as i16;
            list.push(self.prim_color_command());
        }
    }

    /// The horizontal and vertical scale of the resize matrix, if a draw of a
    /// sprite with this header has to resize it: the settings give a size
    /// that differs from the sprite's, or a scale that is not 1.
    fn resize_scales(&self, header: &SpriteHeader) -> Option<(f32, f32)> {
        let (sprite_width, sprite_height) = header.icon_size();
        let resize = (sprite_width != i32::from(self.width) && self.width != 0)
            || (sprite_height != i32::from(self.height) && self.height != 0)
            || self.scale_x != 1.0
            || self.scale_y != 1.0;
        resize.then(|| {
            (
                self.scale_x * f32::from(self.width) / sprite_width as f32,
                self.scale_y * f32::from(self.height) / sprite_height as f32,
            )
        })
    }

    /// If the draw has to resize the sprite, builds the scale matrix, converts
    /// it into the pool and multiplies it onto the model-view stack
    /// (`func_800E204C`).
    #[doc(alias = "func_800E204C")]
    pub fn scale_to_size<M: SpriteMatrices>(
        &mut self,
        list: &mut DisplayList,
        matrices: &mut M,
        sprite: &SpriteAsset,
    ) {
        let scales = self.resize_scales(&sprite.header());
        push_resize(list, matrices, &mut self.scale_matrix, scales);
    }

    /// Points the segments 2 and 1 at the sprite's data and calls the
    /// display list of `frame` (`func_800E2180`).
    #[doc(alias = "func_800E2180")]
    pub fn call_frame(&self, list: &mut DisplayList, sprite: &SpriteAsset, frame: i32) {
        let header = sprite.header();
        bind_segments(list, sprite, &header);
        call_frame_list(list, sprite, &header, frame);
    }

    /// Takes the resize matrix off again, if [`SpriteRenderer::scale_to_size`]
    /// put one on (`func_800E2260`).
    #[doc(alias = "func_800E2260")]
    pub fn unscale(&self, list: &mut DisplayList, sprite: &SpriteAsset) {
        if self.resize_scales(&sprite.header()).is_some() {
            list.push(Command::PopMatrix { count: 1 });
        }
    }

    /// The resize, the frame and the resize taken off again: what
    /// [`SpriteRenderer::scale_to_size`], [`SpriteRenderer::call_frame`] and
    /// [`SpriteRenderer::unscale`] write one after the other, with the header
    /// read once.
    fn draw_resized_frame<M: SpriteMatrices>(
        &mut self,
        list: &mut DisplayList,
        matrices: &mut M,
        sprite: &SpriteAsset,
        frame: i32,
    ) {
        let header = sprite.header();
        let scales = self.resize_scales(&header);
        push_resize(list, matrices, &mut self.scale_matrix, scales);
        bind_segments(list, sprite, &header);
        call_frame_list(list, sprite, &header, frame);
        if scales.is_some() {
            list.push(Command::PopMatrix { count: 1 });
        }
    }

    /// Ends a draw: restores what the render state turned off (a pipe sync
    /// first, then the colour dither and the alpha test), the face culling,
    /// and resets the settings (`func_800E22F0`).
    #[doc(alias = "func_800E22F0")]
    pub fn finish_draw(&mut self, list: &mut DisplayList) {
        if !self.dithers() || self.blend_alpha != 0 {
            list.push(Command::PipeSync);
            if !self.dithers() {
                list.push(Command::SetColorDither(ColorDither::MagicSquare));
            }
            if self.blend_alpha != 0 {
                list.push(Command::SetAlphaCompare(AlphaCompare::None));
            }
        }
        restore_face_culling(list);
        self.reset();
    }

    /// Draws a frame of a sprite at the current matrix, with the settings
    /// (`func_800E2A3C`).
    #[doc(alias = "func_800E2A3C")]
    pub fn draw_frame_here<M: SpriteMatrices>(
        &mut self,
        target: &mut DrawTarget<'_, M>,
        sprite: &SpriteAsset,
        frame: i32,
    ) {
        self.write_render_state(target.list);
        self.draw_resized_frame(target.list, target.matrices, sprite, frame);
        self.finish_draw(target.list);
    }

    /// The matrix of a billboard: the camera's rotation (or the identity),
    /// the roll, the translation, the rotation of the sprite and its scale, as
    /// the draw functions build them.
    fn build_matrix(
        &self,
        stack: &mut MatrixStack,
        view: &View,
        placement: &Placement,
        scale: &Scale,
    ) {
        match placement.rotation {
            Rotation::FaceCamera => {
                stack.reset_to(view.camera_to_world());
                if self.roll != 0.0 {
                    stack.rotate_roll(self.roll);
                }
            }
            Rotation::Fixed(_) => stack.reset_to_identity(),
        }
        stack.set_translation(
            placement.position.x,
            placement.position.y,
            placement.position.z,
        );
        if let Rotation::Fixed(Some(rotation)) = placement.rotation {
            stack.rotate_yaw_pitch_roll(rotation.x, rotation.y, rotation.z);
        }
        if scale.given || placement.flip {
            stack.scale_xyz(
                if placement.flip { -scale.x } else { scale.x },
                scale.y,
                scale.z,
            );
        }
    }

    /// Builds the matrix of a billboard, writes it into the pool and loads it
    /// onto the model-view stack.
    fn push_world_matrix<M: SpriteMatrices>(
        &self,
        target: &mut DrawTarget<'_, M>,
        view: &View,
        placement: &Placement,
        scale: &Scale,
    ) {
        self.build_matrix(target.stack, view, placement, scale);
        let slot = target.matrices.write_stack_top(target.stack);
        target.list.push(load_model_view(slot));
    }

    /// Draws a billboard that faces the camera at `position` outside a batch
    /// (`func_800E2AA4`): culled, the render state, the matrix, the resize,
    /// the frame, the end. A culled sprite only resets the settings. The
    /// `scale` is the three scales of the sprite, if the caller gives them.
    #[doc(alias = "func_800E2AA4")]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_billboard<M: SpriteMatrices>(
        &mut self,
        target: &mut DrawTarget<'_, M>,
        view: &View,
        sprite: &SpriteAsset,
        frame: i32,
        flip: bool,
        position: &Vec3,
        scale: Option<&Vec3>,
    ) {
        self.draw_world_sprite(
            target,
            view,
            sprite,
            frame,
            flip,
            position,
            Rotation::FaceCamera,
            scale,
        );
    }

    /// Draws a sprite with a rotation of its own at `position` outside a
    /// batch (`func_800E2C54`); the rotation is in degrees (pitch, yaw, roll),
    /// if the caller gives it.
    #[doc(alias = "func_800E2C54")]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_rotated<M: SpriteMatrices>(
        &mut self,
        target: &mut DrawTarget<'_, M>,
        view: &View,
        sprite: &SpriteAsset,
        frame: i32,
        flip: bool,
        position: &Vec3,
        rotation: Option<&Vec3>,
        scale: Option<&Vec3>,
    ) {
        self.draw_world_sprite(
            target,
            view,
            sprite,
            frame,
            flip,
            position,
            Rotation::Fixed(rotation.copied()),
            scale,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_world_sprite<M: SpriteMatrices>(
        &mut self,
        target: &mut DrawTarget<'_, M>,
        view: &View,
        sprite: &SpriteAsset,
        frame: i32,
        flip: bool,
        position: &Vec3,
        rotation: Rotation,
        scale: Option<&Vec3>,
    ) {
        let scale = Scale::of(scale);
        if !self.cull_by_distance(view, sprite, position, scale.x, scale.y) {
            self.reset();
            return;
        }
        self.write_render_state(target.list);
        let placement = Placement {
            position: *position,
            rotation,
            flip,
        };
        self.push_world_matrix(target, view, &placement, &scale);
        self.draw_resized_frame(target.list, target.matrices, sprite, frame);
        target.list.push(Command::PopMatrix { count: 1 });
        self.finish_draw(target.list);
    }

    /// Opens a batch of draws of `sprite` in the world: the render state, the
    /// segments, and the sprite remembered (`func_800E2594`).
    #[doc(alias = "func_800E2594")]
    pub fn begin_batch(&mut self, list: &mut DisplayList, sprite: &SpriteAsset) {
        self.write_render_state(list);
        bind_segments(list, sprite, &sprite.header());
        self.batch_sprite = Some(sprite.clone());
    }

    /// Draws a frame of the batch's sprite with the settings: the primitive
    /// colour if the alpha changed, the resize, the frame (`func_800E2630`).
    ///
    /// # Panics
    ///
    /// If no batch is open.
    #[doc(alias = "func_800E2630")]
    pub fn draw_batched_frame<M: SpriteMatrices>(
        &mut self,
        list: &mut DisplayList,
        matrices: &mut M,
        frame: i32,
        alpha: i32,
    ) {
        self.update_alpha(list, alpha);
        let sprite = self.batch_sprite.as_ref().expect(BATCH_OPEN);
        let header = sprite.header();
        let scales = self.resize_scales(&header);
        push_resize(list, matrices, &mut self.scale_matrix, scales);
        call_frame_list(list, sprite, &header, frame);
        if scales.is_some() {
            list.push(Command::PopMatrix { count: 1 });
        }
    }

    /// Draws a billboard of the batch's sprite (`func_800E2720`); false if it
    /// is culled.
    ///
    /// # Panics
    ///
    /// If no batch is open.
    #[doc(alias = "func_800E2720")]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_batched_billboard<M: SpriteMatrices>(
        &mut self,
        target: &mut DrawTarget<'_, M>,
        view: &View,
        frame: i32,
        flip: bool,
        position: &Vec3,
        scale: Option<&Vec3>,
        alpha: i32,
    ) -> bool {
        self.draw_batched_world_sprite(
            target,
            view,
            frame,
            flip,
            position,
            Rotation::FaceCamera,
            scale,
            alpha,
        )
    }

    /// Draws a sprite of the batch with a rotation of its own
    /// (`func_800E28A4`); false if it is culled.
    ///
    /// # Panics
    ///
    /// If no batch is open.
    #[doc(alias = "func_800E28A4")]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_batched_rotated<M: SpriteMatrices>(
        &mut self,
        target: &mut DrawTarget<'_, M>,
        view: &View,
        frame: i32,
        flip: bool,
        position: &Vec3,
        rotation: Option<&Vec3>,
        scale: Option<&Vec3>,
        alpha: i32,
    ) -> bool {
        self.draw_batched_world_sprite(
            target,
            view,
            frame,
            flip,
            position,
            Rotation::Fixed(rotation.copied()),
            scale,
            alpha,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_batched_world_sprite<M: SpriteMatrices>(
        &mut self,
        target: &mut DrawTarget<'_, M>,
        view: &View,
        frame: i32,
        flip: bool,
        position: &Vec3,
        rotation: Rotation,
        scale: Option<&Vec3>,
        alpha: i32,
    ) -> bool {
        let scale = Scale::of(scale);
        let header = self.batch_sprite.as_ref().expect(BATCH_OPEN).header();
        if !self.cull(view, || header.icon_size(), position, scale.x, scale.y) {
            return false;
        }
        let placement = Placement {
            position: *position,
            rotation,
            flip,
        };
        self.push_world_matrix(target, view, &placement, &scale);
        self.draw_batched_frame(target.list, target.matrices, frame, alpha);
        target.list.push(Command::PopMatrix { count: 1 });
        true
    }

    /// Closes the batch in the world: the end of a draw, and no sprite
    /// remembered (`func_800E2A14`).
    #[doc(alias = "func_800E2A14")]
    pub fn end_batch(&mut self, list: &mut DisplayList) {
        self.finish_draw(list);
        self.batch_sprite = None;
    }

    /// The size to draw a sprite on the screen at: the override of the
    /// settings, else four times the sprite's size in quarters.
    fn draw_size(&self, header: &SpriteHeader) -> (i32, i32) {
        let (quarter_width, quarter_height) = header.size_in_quarters();
        (
            size_or(self.width, quarter_width),
            size_or(self.height, quarter_height),
        )
    }

    /// How a sprite on the screen with this header is sized, with `scale_x`
    /// as the horizontal scale.
    fn screen_fit(&self, header: &SpriteHeader, scale_x: f32) -> ScreenFit {
        let quarters = header.size_in_quarters();
        let size = self.draw_size(header);
        ScreenFit {
            icon: header.icon_size(),
            quarters,
            size,
            scale_x,
            scaled: (
                scale_x * size.0 as f32 / quarters.0 as f32,
                self.scale_y * size.1 as f32 / quarters.1 as f32,
            ),
        }
    }

    /// The matrix of a sprite on the screen: at `translation`, turned by the
    /// roll and, if the size or a scale asks for it, scaled from the icon to
    /// the size to draw at; written into the pool and loaded onto the
    /// model-view stack.
    fn push_screen_matrix<M: SpriteMatrices>(
        &self,
        target: &mut DrawTarget<'_, M>,
        fit: &ScreenFit,
        translation: &Vec3,
    ) {
        let stack = &mut *target.stack;
        stack.reset_to_identity();
        stack.set_translation(translation.x, translation.y, translation.z);
        if self.roll != 0.0 {
            stack.rotate_roll(self.roll);
        }
        if fit.size != fit.icon || fit.scale_x != 1.0 || self.scale_y != 1.0 {
            stack.scale_xyz(
                fit.scaled.0 * fit.quarters.0 as f32 / fit.icon.0 as f32,
                fit.scaled.1 * fit.quarters.1 as f32 / fit.icon.1 as f32,
                1.0,
            );
        }
        let slot = target.matrices.write_stack_top(stack);
        target.list.push(load_model_view(slot));
    }

    /// Draws a sprite on the screen at `position` in pixels (`func_800E2E48`):
    /// the orthographic projection, the render state, the matrix at the
    /// position with the roll and the resize, the frame, the end of the draw,
    /// and the view's projection again. The position is the top left corner of
    /// the frame (the original's is a vector of three, whose third element it
    /// does not read).
    ///
    /// # Panics
    ///
    /// As [`ViewContext::reload_projection`].
    #[doc(alias = "func_800E2E48")]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_screen_sprite<M: SpriteMatrices>(
        &mut self,
        target: &mut DrawTarget<'_, M>,
        projection: &mut ViewContext,
        widescreen: &WidescreenSetting,
        environment: &mut impl SpriteEnvironment,
        sprite: &SpriteAsset,
        frame: i32,
        position: &[i32; 2],
    ) {
        projection.load_orthographic(target.list, target.matrices, false, widescreen);
        self.write_render_state(target.list);
        let header = sprite.header();
        let fit = self.screen_fit(&header, self.adjusted_scale_x(environment));
        let translation = Vec3 {
            x: position[0].wrapping_sub(SCREEN_ORIGIN_X) as f32,
            y: SCREEN_ORIGIN_Y.wrapping_sub(position[1]) as f32,
            z: self.depth,
        };
        self.push_screen_matrix(target, &fit, &translation);
        bind_segments(target.list, sprite, &header);
        call_frame_list(target.list, sprite, &header, frame);
        target.list.push(Command::PopMatrix { count: 1 });
        self.finish_draw(target.list);
        projection.reload_projection(target.list);
    }

    /// Draws a sprite on the screen with `position` as the middle of the
    /// frame if the frame has no offset of its own (`func_800E30E0`);
    /// otherwise like [`SpriteRenderer::draw_screen_sprite`].
    #[doc(alias = "func_800E30E0")]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_screen_sprite_centered<M: SpriteMatrices>(
        &mut self,
        target: &mut DrawTarget<'_, M>,
        projection: &mut ViewContext,
        widescreen: &WidescreenSetting,
        environment: &mut impl SpriteEnvironment,
        sprite: &SpriteAsset,
        frame: i32,
        position: &[i32; 2],
    ) {
        let entry = sprite.frame_entry(frame);
        let mut top_left = *position;
        if entry.offset_x == 0 && entry.offset_y == 0 {
            let scale_x = self.adjusted_scale_x(environment);
            let (width, height) = self.draw_size(&sprite.header());
            top_left = [
                truncate_to_i32(position[0] as f32 - scale_x * width as f32 / 2.0_f32),
                truncate_to_i32(position[1] as f32 - self.scale_y * height as f32 / 2.0_f32),
            ];
        }
        self.draw_screen_sprite(
            target,
            projection,
            widescreen,
            environment,
            sprite,
            frame,
            &top_left,
        );
    }

    /// Opens a batch of draws on the screen: the render state, the segments,
    /// the sprite remembered and the orthographic projection (`func_800E3220`).
    #[doc(alias = "func_800E3220")]
    pub fn begin_screen_batch<M: SpriteMatrices>(
        &mut self,
        list: &mut DisplayList,
        matrices: &mut M,
        projection: &mut ViewContext,
        widescreen: &WidescreenSetting,
        sprite: &SpriteAsset,
    ) {
        self.write_render_state(list);
        bind_segments(list, sprite, &sprite.header());
        self.screen_batch_sprite = Some(sprite.clone());
        projection.load_orthographic(list, matrices, false, widescreen);
    }

    /// Draws a frame of the screen batch's sprite with its top left corner at
    /// `position` (`func_800E32CC`): the primitive colour if the alpha changed,
    /// the matrix at the position with the frame's offset, the roll and the
    /// resize, and the frame.
    ///
    /// # Panics
    ///
    /// If no screen batch is open.
    #[doc(alias = "func_800E32CC")]
    pub fn draw_batched_screen_frame<M: SpriteMatrices>(
        &mut self,
        target: &mut DrawTarget<'_, M>,
        frame: i32,
        position: &[i32; 2],
        alpha: i32,
    ) {
        let entry = self
            .screen_batch_sprite
            .as_ref()
            .expect(SCREEN_BATCH_OPEN)
            .frame_entry(frame);
        self.update_alpha(target.list, alpha);
        let sprite = self.screen_batch_sprite.as_ref().expect(SCREEN_BATCH_OPEN);
        let header = sprite.header();
        let fit = self.screen_fit(&header, self.scale_x);
        let translation = Vec3 {
            x: f32::from(entry.offset_x) * fit.scaled.0
                + position[0].wrapping_sub(SCREEN_ORIGIN_X) as f32,
            y: SCREEN_ORIGIN_Y.wrapping_sub(position[1]) as f32
                - f32::from(entry.offset_y) * fit.scaled.1,
            z: SCREEN_BATCH_DEPTH,
        };
        self.push_screen_matrix(target, &fit, &translation);
        call_frame_list(target.list, sprite, &header, frame);
        target.list.push(Command::PopMatrix { count: 1 });
    }

    /// Draws a frame of the screen batch's sprite with `position` as the
    /// middle of the frame (`func_800E35E0`).
    ///
    /// # Panics
    ///
    /// If no screen batch is open.
    #[doc(alias = "func_800E35E0")]
    pub fn draw_batched_screen_frame_centered<M: SpriteMatrices>(
        &mut self,
        target: &mut DrawTarget<'_, M>,
        frame: i32,
        position: &[i32; 2],
        alpha: i32,
    ) {
        let sprite = self.screen_batch_sprite.as_ref().expect(SCREEN_BATCH_OPEN);
        let (width, height) = self.draw_size(&sprite.header());
        let top_left = [
            position[0].wrapping_sub(width / 2),
            position[1].wrapping_sub(height / 2),
        ];
        self.draw_batched_screen_frame(target, frame, &top_left, alpha);
    }

    /// Closes the batch on the screen: the end of a draw, no sprite
    /// remembered, and the view's projection again (`func_800E368C`).
    ///
    /// # Panics
    ///
    /// As [`ViewContext::reload_projection`].
    #[doc(alias = "func_800E368C")]
    pub fn end_screen_batch(&mut self, list: &mut DisplayList, projection: &ViewContext) {
        self.finish_draw(list);
        self.screen_batch_sprite = None;
        projection.reload_projection(list);
    }
}

/// The rotation of a sprite in the world.
#[derive(Debug, Clone, Copy)]
enum Rotation {
    /// The sprite faces the camera: the camera's rotation is the base, and
    /// the roll of the settings turns it.
    FaceCamera,
    /// The sprite starts from the identity and has this rotation (pitch,
    /// yaw, roll), if any.
    Fixed(Option<Vec3>),
}

/// Where and how a sprite of the world is placed.
struct Placement {
    /// The position of the sprite's matrix (the world position, see the
    /// module doc).
    position: Vec3,
    /// The rotation.
    rotation: Rotation,
    /// Whether the sprite is mirrored.
    flip: bool,
}

/// The three scales of a sprite of the world: the caller's, or 1.
struct Scale {
    x: f32,
    y: f32,
    z: f32,
    /// Whether the caller gave the scales (the matrix is scaled then even
    /// if the sprite is not flipped).
    given: bool,
}

impl Scale {
    fn of(scale: Option<&Vec3>) -> Scale {
        match scale {
            Some(scale) => Scale {
                x: scale.x,
                y: scale.y,
                z: scale.z,
                given: true,
            },
            None => Scale {
                x: 1.0,
                y: 1.0,
                z: 1.0,
                given: false,
            },
        }
    }
}

/// The render mode a combine mode chooses (`func_800E1DF4`): the settings
/// keep the byte, this is what the render state reads in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpriteBlend {
    /// Mode 1: with the depth buffer, translucent, the depth not updated.
    DepthTranslucent,
    /// Mode 2: with the depth buffer, opaque, the depth not updated.
    DepthOpaque,
    /// Mode 3: with the depth buffer and its update, translucent; the blend
    /// alpha becomes 0x80, which turns the alpha test on.
    DepthAlphaTest,
    /// Mode 4: with the depth buffer and its update, translucent, the
    /// coverage saved.
    DepthSaveCoverage,
    /// Mode 5: without the depth buffer, the coverage saved.
    FlatSaveCoverage,
    /// Every other mode (0 and above 5): without the depth buffer.
    Flat,
}

impl SpriteBlend {
    /// What the combine mode `mode` chooses.
    pub fn of(mode: u8) -> SpriteBlend {
        match mode {
            1 => SpriteBlend::DepthTranslucent,
            2 => SpriteBlend::DepthOpaque,
            3 => SpriteBlend::DepthAlphaTest,
            4 => SpriteBlend::DepthSaveCoverage,
            5 => SpriteBlend::FlatSaveCoverage,
            _ => SpriteBlend::Flat,
        }
    }

    /// Whether the sprite is drawn with the depth buffer (`G_ZBUFFER`).
    pub fn uses_depth(self) -> bool {
        !matches!(self, SpriteBlend::FlatSaveCoverage | SpriteBlend::Flat)
    }

    /// The render mode.
    pub fn render_mode(self) -> RenderMode {
        match self {
            SpriteBlend::DepthTranslucent => {
                depth_mode(DepthMode::Translucent, CoverageMode::Full, false)
            }
            SpriteBlend::DepthOpaque => depth_mode(DepthMode::Opaque, CoverageMode::Full, false),
            SpriteBlend::DepthAlphaTest => {
                depth_mode(DepthMode::Translucent, CoverageMode::Full, true)
            }
            SpriteBlend::DepthSaveCoverage => {
                depth_mode(DepthMode::Translucent, CoverageMode::Save, true)
            }
            SpriteBlend::FlatSaveCoverage => flat_mode(DepthMode::Opaque, CoverageMode::Save),
            SpriteBlend::Flat => flat_mode(DepthMode::Opaque, CoverageMode::Full),
        }
    }
}

/// How a sprite on the screen is sized.
struct ScreenFit {
    /// The sprite's icon size, width and height.
    icon: (i32, i32),
    /// The sprite's size in quarters.
    quarters: (i32, i32),
    /// The size to draw at ([`SpriteRenderer::draw_size`]).
    size: (i32, i32),
    /// The horizontal scale: the settings', corrected for the aspect ratio
    /// or not.
    scale_x: f32,
    /// The scales times the size to draw at, in quarters of the sprite.
    scaled: (f32, f32),
}

/// The override `override_size` if it is not 0, else four times the size in
/// quarters.
fn size_or(override_size: i16, quarters: i32) -> i32 {
    if override_size != 0 {
        i32::from(override_size)
    } else {
        quarters.wrapping_mul(4)
    }
}

/// Points the segments 2 and 1 at the sprite's image data and vertex data.
fn bind_segments(list: &mut DisplayList, sprite: &SpriteAsset, header: &SpriteHeader) {
    list.push(Command::SetSegment {
        segment: Segment::new(2),
        base: sprite.address(header.segment_2_offset()),
    });
    list.push(Command::SetSegment {
        segment: Segment::new(1),
        base: sprite.address(header.segment_1_offset()),
    });
}

/// Calls the display list of a frame: the sprite's list of commands,
/// `display_list_index` commands in.
fn call_frame_list(
    list: &mut DisplayList,
    sprite: &SpriteAsset,
    header: &SpriteHeader,
    frame: i32,
) {
    let entry = sprite.frame_entry(frame);
    let at = header
        .display_list_offset()
        .wrapping_add(i32::from(entry.display_list_index).wrapping_mul(8));
    list.push(Command::CallList(sprite.address(at)));
}

/// With the `scales` of a resize, builds the scale matrix in `scale_matrix`,
/// converts it into the pool and multiplies it onto the model-view stack.
fn push_resize<M: SpriteMatrices>(
    list: &mut DisplayList,
    matrices: &mut M,
    scale_matrix: &mut Mat4,
    scales: Option<(f32, f32)>,
) {
    if let Some((scale_x, scale_y)) = scales {
        matrix::set_scale(scale_matrix, scale_x, scale_y, 1.0);
        let slot = matrices.write_matrix(scale_matrix);
        list.push(Command::Matrix {
            matrix: slot.address(),
            target: MatrixTarget::ModelView,
            operation: MatrixOperation::Multiply,
            push: true,
        });
    }
}

/// The command that loads the matrix of `slot` onto the model-view stack,
/// pushing the one below.
fn load_model_view(slot: MatrixSlot) -> Command {
    Command::Matrix {
        matrix: slot.address(),
        target: MatrixTarget::ModelView,
        operation: MatrixOperation::Load,
        push: true,
    }
}

/// The render mode of a sprite that is drawn with the depth buffer
/// (combine modes 1 to 4): translucent or opaque blending, the coverage of
/// the mode, depth compare, and the depth update if `update`.
const fn depth_mode(depth: DepthMode, coverage: CoverageMode, update: bool) -> RenderMode {
    RenderMode {
        antialias: false,
        depth_compare: true,
        depth_update: update,
        image_read: true,
        color_on_coverage: false,
        coverage,
        depth_mode: depth,
        coverage_times_alpha: false,
        alpha_from_coverage: false,
        force_blend: true,
        first_cycle: Blend::ALPHA_OVER_MEMORY,
        second_cycle: Blend::ALPHA_OVER_MEMORY,
    }
}

/// The render mode of a sprite without the depth buffer (combine mode 5 and
/// the default).
const fn flat_mode(depth: DepthMode, coverage: CoverageMode) -> RenderMode {
    RenderMode {
        antialias: false,
        depth_compare: false,
        depth_update: false,
        image_read: true,
        color_on_coverage: false,
        coverage,
        depth_mode: depth,
        coverage_times_alpha: false,
        alpha_from_coverage: false,
        force_blend: true,
        first_cycle: Blend::ALPHA_OVER_MEMORY,
        second_cycle: Blend::ALPHA_OVER_MEMORY,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_are_white_opaque_and_scale_one() {
        let mut renderer = SpriteRenderer::zeroed();
        renderer.reset();
        assert_eq!(renderer.prim_color, [255; 3]);
        assert_eq!((renderer.alpha, renderer.dither), (255, 255));
        assert_eq!(renderer.draw_distance, DEFAULT_DRAW_DISTANCE);
        assert_eq!(
            (renderer.scale_x, renderer.scale_y, renderer.depth),
            (1.0, 1.0, -10.0)
        );
        assert_eq!(renderer.env_color, [0; 3]);
    }

    #[test]
    fn the_setters_keep_the_low_bits_of_their_argument() {
        let mut renderer = SpriteRenderer::zeroed();
        renderer.set_blend_alpha(0x1_80);
        renderer.set_alpha(0x1_0001);
        renderer.set_size(0x1_0005, -1);
        renderer.set_combine_mode(0x102);
        renderer.set_scale(2.5);
        assert_eq!(renderer.blend_alpha, 0x80);
        assert_eq!(renderer.alpha, 1);
        assert_eq!((renderer.width, renderer.height), (5, -1));
        assert_eq!(renderer.combine_mode, 2);
        assert_eq!((renderer.scale_x, renderer.scale_y), (2.5, 2.5));
        renderer.set_grey(7);
        assert_eq!(renderer.prim_color, [7; 3]);
    }

    #[test]
    fn combine_mode_three_sets_the_blend_alpha_and_the_alpha_test() {
        let mut renderer = SpriteRenderer::zeroed();
        renderer.reset();
        renderer.combine_mode = 3;
        let mut list = DisplayList::new();
        renderer.write_render_state(&mut list);
        assert_eq!(renderer.blend_alpha, 0x80);
        let commands = list.commands();
        assert_eq!(
            commands[commands.len() - 2..],
            [
                Command::SetAlphaCompare(AlphaCompare::Threshold),
                Command::SetBlendColor(Rgba8::new(0, 0, 0, 0x80))
            ]
        );
    }

    #[test]
    fn combine_modes_beyond_five_draw_without_the_depth_buffer() {
        for mode in [0, 6, 255] {
            assert_eq!(SpriteBlend::of(mode), SpriteBlend::Flat);
        }
        assert!(SpriteBlend::of(4).uses_depth());
        assert!(!SpriteBlend::of(5).uses_depth());
        let mut renderer = SpriteRenderer::zeroed();
        renderer.reset();
        renderer.combine_mode = 1;
        let mut list = DisplayList::new();
        renderer.write_render_state(&mut list);
        assert!(list.commands().contains(&Command::GeometryMode {
            clear: GeometryMode::NONE,
            set: GeometryMode::Z_BUFFER,
        }));
    }

    #[test]
    fn finishing_a_draw_restores_what_the_state_turned_off_and_resets() {
        let mut renderer = SpriteRenderer::zeroed();
        renderer.reset();
        renderer.dither = 0;
        renderer.blend_alpha = 9;
        renderer.alpha = 3;
        let mut list = DisplayList::new();
        renderer.finish_draw(&mut list);
        assert_eq!(list.len(), 4);
        assert_eq!(list.commands()[0], Command::PipeSync);
        assert_eq!(
            list.commands()[1],
            Command::SetColorDither(ColorDither::MagicSquare)
        );
        assert_eq!(
            list.commands()[2],
            Command::SetAlphaCompare(AlphaCompare::None)
        );
        assert_eq!((renderer.alpha, renderer.blend_alpha), (255, 0));
    }
}
