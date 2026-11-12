//! The bitmap-font text printer: the style of the text, the commands that
//! prepare the RDP for text, and the drawing of a glyph, a string and a
//! centred string (`core2/1E91790.c`, the text part; the weather particles
//! of the same TU are `bt_render::particles`).
//!
//! # What the original does
//!
//! The printer keeps one global text style (`D_801282C0`): the colour and
//! alpha, whether the glyphs shake, the font, the spacing mode, the id of a
//! gradient texture and the size. A caller sets what it wants through the
//! setters, begins (`func_800B7F14`: the commands that set the RDP up for
//! text with the style's colour and, with a gradient, a second texture that
//! the glyph is multiplied with), draws glyphs or strings at positions,
//! and ends (`func_800B811C`). A glyph is drawn by loading its pixels from
//! the font's glyph sheet into the texture memory (the format of the sheet
//! decides the commands) and drawing a textured rectangle of the glyph's
//! size times the style's scale, at a position that is centred on the
//! glyph's middle in proportional spacing. The width of a glyph is its
//! drawn width; a string advances by the glyph's widths (proportional) or
//! by the font's default width (fixed).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800B7EA0` | [`TextStyle::load_gradient_texture`] |
//! | `func_800B7F14` | [`TextStyle::begin`] |
//! | `func_800B80D0` | [`TextStyle::set_color_command`] |
//! | `func_800B811C` | [`TextStyle::end`] |
//! | `func_800B8148` | [`TextStyle::look_up_glyph`] |
//! | `func_800B81CC` | [`TextStyle::draw_glyph`] |
//! | `func_800B8C50` | [`TextStyle::reset`] |
//! | `func_800B8C8C` | [`TextStyle::set_alpha`] |
//! | `func_800B8C98` | [`TextStyle::set_font`] |
//! | `func_800B8CA4` | [`TextStyle::set_shakiness`] |
//! | `func_800B8CB0` | [`TextStyle::set_proportional`] |
//! | `func_800B8CBC` | [`TextStyle::set_color`] |
//! | `func_800B8CE0` | [`TextStyle::set_gradient_asset`] |
//! | `func_800B8CF0` | [`TextStyle::set_scale`] |
//! | `func_800B8CFC` | [`TextStyle::string_width`] |
//! | `func_800B8DEC` | [`TextStyle::draw_character`] |
//! | `func_800B8E28` | [`TextStyle::draw_string`] |
//! | `func_800B8F88` | [`TextStyle::draw_string_centered`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_801282C0` | [`TextStyle`], passed in |
//! | `D_801282C5` | [`TextStyle::drawing`] |
//! | `D_801282C6` | [`TextStyle::font`] |
//! | `D_801282D0` | [`TextStyle::glyph_format`] |
//! | `D_801282D4` | [`TextStyle::scale`] |
//! | `D_8011A630`, `D_8011A668` | [`StaticData::TextSetup`], [`StaticData::TextEnd`] |
//!
//! The fonts (`D_8011B560`, `bt_render::sprite::font`) and the random stream
//! (`bt_core::math::rng`, `func_800DC178`) are passed in.
//!
//! # Equivalence decisions
//!
//! * **The style is a struct, passed in.** Its bytes 0xD to 0xF and what lies
//!   behind are no part of it (nothing of this TU touches them); the oracle
//!   keeps them as they are.
//! * **Names from what the fields do.** `unk_5` is set by `begin` and cleared
//!   by `end`: [`TextStyle::drawing`]. `unk_7` chooses the spacing
//!   ([`TextStyle::proportional`]); `unk_8` is the state of a string in
//!   proportional spacing, set after the first glyph
//!   ([`TextStyle::first_glyph_placed`]); the byte at +0xC is the font's
//!   readiness, which `begin` stores and the drawing functions test
//!   ([`TextStyle::font_ready`]); `unk_A` and `unk_B` are the width and height
//!   of the gradient texture ([`TextStyle::gradient_width`],
//!   [`TextStyle::gradient_height`]), which no function reads.
//! * **Stores into bytes truncate.** The setters store `s32` arguments into
//!   bytes: the port casts the same way (`as u8`), also for the colour,
//!   whose arguments are `s8`. The font readiness is the `s32` answer of
//!   `func_800D3724` stored into a byte.
//! * **The gradient id** is the asset id minus 0xC24, stored in a byte: the
//!   gradient textures are the assets 0xC25 and up; id 0 means none.
//! * **A missing gradient sprite** (the cache cannot load it) is a NULL
//!   pointer for the original's `func_800AF614`, which stops; the port
//!   panics ([`TextStyle::load_gradient_texture`]).
//! * **`func_800B8DEC` returns nothing** although declared `int`; the one
//!   caller (`overlays/fx/kern.c`) ignores it (D finding).
//! * **The glyph's pixels are an [`Address::Asset`]** of the font's asset:
//!   the original writes the address of the sheet plus the sheet's data
//!   base plus the glyph's offset (`func_800B0D60` and the entry's word).
//! * **The position of a rectangle** follows `gSPScisTextureRectangle`
//!   ([`Command::scissored_texture_rectangle`]): the glyph is clipped at the
//!   left and the top of the screen, and the texture coordinate moves on by
//!   the part cut off. Each edge is `(s32)(coordinate * 4.0)`; the console
//!   stops where that does not fit an `i32` (R-4.5b), which `truncate_to_i32`
//!   reproduces; the oracle's ranges keep the positions on the screen \[A\].
//! * **The glyph formats** are those of the font sheets: RGBA 32, IA 16, IA 8,
//!   I 8 and I 4 (the 4-bit glyphs are loaded as 8-bit texels of half the
//!   width and described as 4-bit afterwards). A sheet with another flag
//!   draws nothing and the function returns 0.
//!
//! # Not ported here
//!
//! The commands that this printer shares with the print queue of
//! `core2/1E8F430.c` are the queue's own functions
//! (`bt_render::sprite::print_queue`).

use bt_assets::cache::AssetData;
use bt_assets::texture::FontHeader;
use bt_core::math::color::Rgba8;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::rng::Rng;

use crate::gfx::combine::{
    AlphaCombine, AlphaFactor, AlphaTerm, ColorA, ColorB, ColorC, ColorCombine, ColorD,
    CombineCycle, CombineMode,
};
use crate::gfx::display_list::{
    Address, AssetId, Command, CycleType, DisplayList, ImageFormat, PixelSize, RenderMode,
    StaticData, TexelCoord, TextureFilter, TileIndex, TileWrap,
};
use crate::gfx::modes::{Blend, CoverageMode, DepthMode};

use super::font::{FontTable, GlyphEntry};
use super::frame_texture::{
    FORMAT_CI8, FORMAT_I4, FORMAT_I8, FORMAT_IA8, FORMAT_IA16, FORMAT_RGBA32, load_frame_texture,
};
use super::{SpriteAsset, SpriteAssets};

/// The asset id the gradient id is counted from: the gradient with id `n` is
/// the sprite `GRADIENT_ASSET_BASE + n`.
pub const GRADIENT_ASSET_BASE: i32 = 0xC24;

/// The width of the screen the text is centred on, in pixels.
pub const SCREEN_WIDTH: i32 = 0x130;

/// The texture memory word the gradient texture is loaded to
/// (`func_800B7EA0`).
const GRADIENT_TEXTURE_MEMORY: i32 = 0x100;
/// The render tile of the gradient texture.
const GRADIENT_TILE: i32 = 1;
/// The wrap of the gradient texture: clamped in both directions.
const GRADIENT_WRAP: i32 = 2;

/// The text style (`D_801282C0`, 0x18 bytes).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle {
    /// Red (+0).
    pub red: u8,
    /// Green (+1).
    pub green: u8,
    /// Blue (+2).
    pub blue: u8,
    /// Alpha (+3).
    pub alpha: u8,
    /// The glyphs shake by up to two pixels if not zero (+4,
    /// [`shakes`](Self::shakes)). The flags of the style are bytes: the
    /// setters store the low byte of their argument, and functions that do
    /// not write a flag keep whatever byte it holds.
    pub shakiness: u8,
    /// Set by [`TextStyle::begin`], cleared by [`TextStyle::end`] (+5).
    pub drawing: u8,
    /// The font (+6).
    pub font: u8,
    /// Proportional spacing if not zero, else the font's fixed width (+7,
    /// [`is_proportional`](Self::is_proportional)).
    pub proportional: u8,
    /// In proportional spacing: the first glyph of the string has been
    /// placed, if not zero (+8).
    pub first_glyph_placed: u8,
    /// The gradient texture's id, 0 for none (+9).
    pub gradient: u8,
    /// The width of the gradient texture (+0xA).
    pub gradient_width: u8,
    /// The height of the gradient texture (+0xB).
    pub gradient_height: u8,
    /// The font's glyph sheet is usable if not zero, as `begin` found (+0xC,
    /// [`is_font_ready`](Self::is_font_ready)).
    pub font_ready: u8,
    /// The pixel format flags of the sheet of the last glyph looked up
    /// (+0x10).
    pub glyph_format: i32,
    /// The size factor of the glyphs (+0x14).
    pub scale: f32,
}

impl TextStyle {
    /// A style of zeros (the original's bss before the first reset).
    pub const fn zeroed() -> TextStyle {
        TextStyle {
            red: 0,
            green: 0,
            blue: 0,
            alpha: 0,
            shakiness: 0,
            drawing: 0,
            font: 0,
            proportional: 0,
            first_glyph_placed: 0,
            gradient: 0,
            gradient_width: 0,
            gradient_height: 0,
            font_ready: 0,
            glyph_format: 0,
            scale: 0.0,
        }
    }

    /// White, opaque, font 0, fixed spacing, no shaking and no gradient, at
    /// scale 1 (`func_800B8C50`). The other fields stay.
    #[doc(alias = "func_800B8C50")]
    pub fn reset(&mut self) {
        self.red = 0xFF;
        self.green = 0xFF;
        self.blue = 0xFF;
        self.alpha = 0xFF;
        self.gradient = 0;
        self.proportional = 0;
        self.shakiness = 0;
        self.font = 0;
        self.scale = 1.0;
    }

    /// Whether the glyphs shake.
    pub fn shakes(&self) -> bool {
        self.shakiness != 0
    }

    /// Whether the spacing is proportional.
    pub fn is_proportional(&self) -> bool {
        self.proportional != 0
    }

    /// Whether the font's glyph sheet was usable when the style began.
    pub fn is_font_ready(&self) -> bool {
        self.font_ready != 0
    }

    /// Sets the alpha, the low byte of `alpha` (`func_800B8C8C`).
    #[doc(alias = "func_800B8C8C")]
    pub fn set_alpha(&mut self, alpha: i32) {
        self.alpha = alpha as u8;
    }

    /// Sets the font, the low byte of `font` (`func_800B8C98`).
    #[doc(alias = "func_800B8C98")]
    pub fn set_font(&mut self, font: i32) {
        self.font = font as u8;
    }

    /// Sets the shakiness (`func_800B8CA4`).
    #[doc(alias = "func_800B8CA4")]
    pub fn set_shakiness(&mut self, shakiness: i32) {
        self.shakiness = shakiness as u8;
    }

    /// Sets the spacing mode, proportional for a value that is not zero
    /// (`func_800B8CB0`).
    #[doc(alias = "func_800B8CB0")]
    pub fn set_proportional(&mut self, proportional: i32) {
        self.proportional = proportional as u8;
    }

    /// Sets the colour (`func_800B8CBC`; the arguments are `s8` in the
    /// original).
    #[doc(alias = "func_800B8CBC")]
    pub fn set_color(&mut self, red: i8, green: i8, blue: i8) {
        self.red = red as u8;
        self.green = green as u8;
        self.blue = blue as u8;
    }

    /// Sets the gradient texture by its asset id (`func_800B8CE0`): the id
    /// is stored relative to [`GRADIENT_ASSET_BASE`], in a byte.
    #[doc(alias = "func_800B8CE0")]
    pub fn set_gradient_asset(&mut self, asset_id: i32) {
        self.gradient = asset_id.wrapping_sub(GRADIENT_ASSET_BASE) as u8;
    }

    /// Sets the size factor (`func_800B8CF0`).
    #[doc(alias = "func_800B8CF0")]
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }

    /// Loads the sprite `asset_id` as the gradient texture (`func_800B7EA0`):
    /// the frame 0 into texture memory word 0x100, as render tile 1 with both
    /// directions clamped; the frame's size is kept in the style.
    ///
    /// # Panics
    ///
    /// If the cache cannot load the sprite: the original passes NULL on.
    #[doc(alias = "func_800B7EA0")]
    pub fn load_gradient_texture(
        &mut self,
        list: &mut DisplayList,
        assets: &mut impl SpriteAssets,
        asset_id: i32,
    ) {
        let data = assets
            .asset(asset_id)
            .expect("the gradient sprite is loaded: the original passes NULL on");
        let sprite = SpriteAsset::new(AssetId(asset_id as u32), data);
        let size = load_frame_texture(
            list,
            &sprite,
            0,
            GRADIENT_TEXTURE_MEMORY,
            GRADIENT_TILE,
            GRADIENT_WRAP,
            GRADIENT_WRAP,
        );
        self.gradient_width = size.width as u8;
        self.gradient_height = size.height as u8;
    }

    /// Writes the commands that set the RDP up for text in the style's
    /// colour, with the gradient texture if the style has one, and marks the
    /// style as drawing (`func_800B7F14`). Whether the font is usable is
    /// asked of the cache and kept ([`TextStyle::font_ready`]).
    #[doc(alias = "func_800B7F14")]
    pub fn begin(
        &mut self,
        list: &mut DisplayList,
        fonts: &mut FontTable,
        assets: &mut impl SpriteAssets,
    ) {
        list.push(Command::CallList(Address::Static(StaticData::TextSetup)));
        list.push(Command::SetTextureFilter(if self.font == 1 {
            TextureFilter::Bilerp
        } else {
            TextureFilter::Point
        }));
        self.set_color_command(list);
        if self.gradient != 0 {
            list.push(Command::SetCycleType(CycleType::TwoCycle));
            list.push(Command::SetCombine(GRADIENT_COMBINE));
            list.push(Command::SetRenderMode(GRADIENT_RENDER_MODE));
            self.load_gradient_texture(
                list,
                assets,
                i32::from(self.gradient) + GRADIENT_ASSET_BASE,
            );
        } else {
            list.push(Command::SetCycleType(CycleType::OneCycle));
            list.push(Command::SetCombine(PLAIN_COMBINE));
            list.push(Command::SetRenderMode(PLAIN_RENDER_MODE));
        }
        self.drawing = 1;
        // The `s32` answer is stored into a byte.
        self.font_ready = fonts.is_loaded(i32::from(self.font), assets) as u8;
    }

    /// Writes the command that sets the primitive colour to the style's
    /// colour and alpha (`func_800B80D0`).
    #[doc(alias = "func_800B80D0")]
    pub fn set_color_command(&self, list: &mut DisplayList) {
        list.push(Command::SetPrimColor {
            min_level: 0,
            lod_fraction: 0,
            color: Rgba8::new(self.red, self.green, self.blue, self.alpha),
        });
    }

    /// Calls the list that puts the RDP and the RSP back after text and
    /// marks the style as not drawing (`func_800B811C`).
    #[doc(alias = "func_800B811C")]
    pub fn end(&mut self, list: &mut DisplayList) {
        list.push(Command::CallList(Address::Static(StaticData::TextEnd)));
        self.drawing = 0;
    }

    /// Finds the glyph of `ch` in the style's font (`func_800B8148`): the
    /// sheet, its header and the glyph's index in it, which replaces the
    /// character in the original's argument. `None` if the font has no glyph
    /// for the character or its sheet cannot be loaded. The sheet's pixel
    /// format flags are kept in the style ([`TextStyle::glyph_format`]), as
    /// the original keeps them.
    ///
    /// # Panics
    ///
    /// If the style's font is not a font number, or the sheet is shorter
    /// than its header.
    #[doc(alias = "func_800B8148")]
    pub fn look_up_glyph(
        &mut self,
        fonts: &mut FontTable,
        assets: &mut impl SpriteAssets,
        ch: u8,
    ) -> Option<GlyphSheet> {
        let font = i32::from(self.font);
        let glyph = fonts.glyph_index(font, i32::from(ch));
        if glyph == -1 {
            return None;
        }
        let sheet = fonts.texture(font, assets)?;
        let header = FontHeader::parse(&sheet.bytes()).expect("a font sheet holds its header");
        self.glyph_format = i32::from(header.format_flags());
        Some(GlyphSheet {
            sheet,
            header,
            index: glyph as u8,
        })
    }

    /// Draws the glyph of `ch` with its middle at (`x`, `y`) and returns its
    /// drawn width, scaled; 0 if nothing is drawn (`func_800B81CC`).
    ///
    /// The commands load the glyph's pixels by the sheet's format, and a
    /// textured rectangle draws it. In fixed spacing, and for the first glyph
    /// of a string in proportional spacing, the glyph is centred on `x`; the
    /// glyphs shake by up to two pixels if the style says so.
    ///
    /// # Panics
    ///
    /// As [`TextStyle::look_up_glyph`]; and where the console stops in a
    /// conversion of a position to the rectangle's coordinates.
    #[doc(alias = "func_800B81CC")]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_glyph(
        &mut self,
        list: &mut DisplayList,
        fonts: &mut FontTable,
        assets: &mut impl SpriteAssets,
        rng: &mut Rng,
        x: i32,
        y: i32,
        ch: u8,
    ) -> i32 {
        let font = i32::from(self.font);
        let Some(found) = self.look_up_glyph(fonts, assets, ch) else {
            return 0;
        };
        let glyph = GlyphEntry::read(&found.sheet, i32::from(found.index));
        let image = Address::Asset {
            asset: fonts.asset_id(font),
            offset: found
                .header
                .data_base_offset()
                .wrapping_add(glyph.image_offset),
        };
        let Some(load) = GlyphLoad::of_format(self.glyph_format, &glyph, false) else {
            return 0;
        };
        load.push_commands(list, image, &glyph);

        let mut left = x as f32;
        let width = f32::from(glyph.width) * self.scale;
        let height = f32::from(glyph.height) * self.scale;
        if !self.is_proportional() || self.first_glyph_placed == 0 {
            left -= width * 0.5_f32;
        }
        let mut top = y as f32 - f32::from(glyph.source_height) * 0.5_f32;
        if self.shakes() {
            left += rng.next_float_in(-2.0, 2.0);
            top += rng.next_float_in(-2.0, 2.0);
        }
        let step = truncate_to_i32(1024.0_f32 / self.scale);
        list.push(Command::scissored_texture_rectangle(
            truncate_to_i32(left * 4.0_f32),
            truncate_to_i32(top * 4.0_f32),
            truncate_to_i32((left + width) * 4.0_f32),
            truncate_to_i32((top + height) * 4.0_f32),
            TileIndex::RENDER,
            0,
            0,
            step,
            step,
        ));
        truncate_to_i32(width)
    }

    /// The width of a string, scaled: the widths of its glyphs counted half
    /// at each side, which is where a proportional string's glyphs are
    /// centred (`func_800B8CFC`). Asks the cache for the style's font sheet
    /// for each character.
    ///
    /// # Panics
    ///
    /// As [`FontTable::glyph_width`].
    #[doc(alias = "func_800B8CFC")]
    pub fn string_width(
        &self,
        fonts: &mut FontTable,
        assets: &mut impl SpriteAssets,
        string: &[u8],
    ) -> i32 {
        let font = i32::from(self.font);
        let mut width = 0_i32;
        let mut previous = 0_i32;
        for &ch in string.iter().take_while(|&&ch| ch != 0) {
            let glyph = fonts.glyph_width(font, i32::from(ch), assets);
            width = truncate_to_i32(width as f32 + (glyph.wrapping_add(previous) as f32 * 0.5_f32));
            previous = glyph;
        }
        truncate_to_i32(width as f32 * self.scale)
    }

    /// Draws one character at (`x`, `y`), if the font is ready, as the
    /// first glyph of a string (`func_800B8DEC`).
    #[doc(alias = "func_800B8DEC")]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_character(
        &mut self,
        list: &mut DisplayList,
        fonts: &mut FontTable,
        assets: &mut impl SpriteAssets,
        rng: &mut Rng,
        x: i32,
        y: i32,
        ch: u8,
    ) {
        if self.is_font_ready() {
            self.first_glyph_placed = 0;
            self.draw_glyph(list, fonts, assets, rng, x, y, ch);
        }
    }

    /// Draws a string with its first glyph at `x`, if the font is ready
    /// (`func_800B8E28`). In fixed spacing each glyph advances by the font's
    /// default width times the scale; in proportional spacing the first
    /// advances by half its width and the following by their widths, or by
    /// the scaled default width where a glyph has none.
    ///
    /// # Panics
    ///
    /// As [`TextStyle::draw_glyph`].
    #[doc(alias = "func_800B8E28")]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_string(
        &mut self,
        list: &mut DisplayList,
        fonts: &mut FontTable,
        assets: &mut impl SpriteAssets,
        rng: &mut Rng,
        x: i32,
        y: i32,
        string: &[u8],
    ) {
        if !self.is_font_ready() {
            return;
        }
        let font = i32::from(self.font);
        let scaled = |width: i32| truncate_to_i32(width as f32 * self.scale);
        let (default_advance, fixed_advance) = if self.is_proportional() {
            (scaled(fonts.scaled_default_width(font)), 0)
        } else {
            (0, scaled(i32::from(fonts.default_width(font))))
        };
        self.first_glyph_placed = 0;
        let mut x = x;
        for &ch in string.iter().take_while(|&&ch| ch != 0) {
            let advance = self.draw_glyph(list, fonts, assets, rng, x, y, ch);
            let step = match (self.is_proportional(), self.first_glyph_placed != 0) {
                (false, _) => fixed_advance,
                (true, false) => {
                    self.first_glyph_placed = 1;
                    advance / 2
                }
                (true, true) if advance != 0 => advance,
                (true, true) => default_advance,
            };
            x = x.wrapping_add(step);
        }
    }

    /// Draws a string centred on the screen, which is [`SCREEN_WIDTH`]
    /// pixels wide (`func_800B8F88`).
    ///
    /// # Panics
    ///
    /// As [`TextStyle::draw_string`] and [`TextStyle::string_width`].
    #[doc(alias = "func_800B8F88")]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_string_centered(
        &mut self,
        list: &mut DisplayList,
        fonts: &mut FontTable,
        assets: &mut impl SpriteAssets,
        rng: &mut Rng,
        y: i32,
        string: &[u8],
    ) {
        let width = self.string_width(fonts, assets, string);
        let x = SCREEN_WIDTH.wrapping_sub(width) / 2;
        self.draw_string(list, fonts, assets, rng, x, y, string);
    }
}

/// A glyph found in its font's sheet ([`TextStyle::look_up_glyph`]).
#[derive(Debug, Clone)]
pub struct GlyphSheet {
    /// The font's glyph sheet.
    pub sheet: AssetData,
    /// The sheet's header.
    pub header: FontHeader,
    /// The glyph's index in the sheet.
    pub index: u8,
}

/// How a glyph of a pixel format is loaded and described.
pub(super) struct GlyphLoad {
    /// The format of the texture image and the tiles.
    pub(super) format: ImageFormat,
    /// The pixel size of the texture image and the load tile.
    pub(super) image_size: PixelSize,
    /// The width of the texture image.
    pub(super) image_width: u16,
    /// The line of both tiles in 64-bit words.
    pub(super) line: u16,
    /// The right edge of the load, in quarter texels.
    pub(super) load_right: i32,
    /// The pixel size of the render tile.
    pub(super) render_size: PixelSize,
}

impl GlyphLoad {
    /// The loading of a glyph from a sheet of the format flags `flags`
    /// (RGBA 32, IA 16, IA 8, I 8, I 4); `None` for any other value.
    pub(super) fn of_format(flags: i32, glyph: &GlyphEntry, indexed: bool) -> Option<GlyphLoad> {
        let columns = i32::from(glyph.width);
        let source = u16::from(glyph.source_width);
        let wide = ((columns * 2 + 7) >> 3) as u16;
        let narrow = ((columns + 7) >> 3) as u16;
        let right = (columns - 1) << 2;
        Some(match flags {
            FORMAT_RGBA32 => GlyphLoad {
                format: ImageFormat::Rgba,
                image_size: PixelSize::Bits32,
                image_width: source,
                line: wide,
                load_right: right,
                render_size: PixelSize::Bits32,
            },
            FORMAT_IA16 => GlyphLoad {
                format: ImageFormat::IntensityAlpha,
                image_size: PixelSize::Bits16,
                image_width: source,
                line: wide,
                load_right: right,
                render_size: PixelSize::Bits16,
            },
            FORMAT_IA8 => GlyphLoad {
                format: ImageFormat::IntensityAlpha,
                image_size: PixelSize::Bits8,
                image_width: source,
                line: narrow,
                load_right: right,
                render_size: PixelSize::Bits8,
            },
            FORMAT_I8 => GlyphLoad {
                format: ImageFormat::Intensity,
                image_size: PixelSize::Bits8,
                image_width: source,
                line: narrow,
                load_right: right,
                render_size: PixelSize::Bits8,
            },
            FORMAT_I4 => GlyphLoad {
                format: ImageFormat::Intensity,
                image_size: PixelSize::Bits8,
                image_width: source >> 1,
                line: (((columns >> 1) + 7) >> 3) as u16,
                load_right: (columns - 1) << 1,
                render_size: PixelSize::Bits4,
            },
            FORMAT_CI8 if indexed => GlyphLoad {
                format: ImageFormat::ColorIndex,
                image_size: PixelSize::Bits8,
                image_width: source,
                line: narrow,
                load_right: right,
                render_size: PixelSize::Bits8,
            },
            _ => return None,
        })
    }

    /// The commands that load the glyph's pixels from `image` and describe
    /// them: the texture image, the load tile, the load (between syncs),
    /// the render tile and its size.
    pub(super) fn push_commands(&self, list: &mut DisplayList, image: Address, glyph: &GlyphEntry) {
        let load = self;
        let columns = i32::from(glyph.width);
        let rows = i32::from(glyph.height);
        list.push(Command::SetTextureImage {
            format: load.format,
            size: load.image_size,
            width: load.image_width,
            image,
        });
        list.push(Command::SetTile {
            format: load.format,
            size: load.image_size,
            line: load.line,
            memory_offset: 0,
            tile: TileIndex::LOAD,
            palette: 0,
            t: TileWrap::CLAMP,
            s: TileWrap::CLAMP,
        });
        list.push(Command::LoadSync);
        list.push(Command::LoadTile {
            tile: TileIndex::LOAD,
            left: TexelCoord::from_texels(0),
            top: TexelCoord::from_texels(0),
            right: TexelCoord::from_quarters_wrapping(load.load_right),
            bottom: TexelCoord::from_texels(rows - 1),
        });
        list.push(Command::PipeSync);
        list.push(Command::SetTile {
            format: load.format,
            size: load.render_size,
            line: load.line,
            memory_offset: 0,
            tile: TileIndex::RENDER,
            palette: 0,
            t: TileWrap::CLAMP,
            s: TileWrap::CLAMP,
        });
        list.push(Command::SetTileSize {
            tile: TileIndex::RENDER,
            left: TexelCoord::from_texels(0),
            top: TexelCoord::from_texels(0),
            right: TexelCoord::from_texels(columns - 1),
            bottom: TexelCoord::from_texels(rows - 1),
        });
    }
}

/// The alpha-over-memory blender of both cycles with the depth mode and
/// coverage of text: translucent, no depth test.
const fn text_render_mode(first_cycle: Blend) -> RenderMode {
    RenderMode {
        antialias: false,
        depth_compare: false,
        depth_update: false,
        image_read: true,
        color_on_coverage: false,
        coverage: CoverageMode::Full,
        depth_mode: DepthMode::Translucent,
        coverage_times_alpha: false,
        alpha_from_coverage: false,
        force_blend: true,
        first_cycle,
        second_cycle: Blend::ALPHA_OVER_MEMORY,
    }
}

/// The render mode of text with a gradient (two cycles): the first cycle
/// passes the combined pixel on, the second blends it with the image.
const GRADIENT_RENDER_MODE: RenderMode = text_render_mode(Blend::PASS);

/// The render mode of plain text: translucent in both cycles.
const PLAIN_RENDER_MODE: RenderMode = text_render_mode(Blend::ALPHA_OVER_MEMORY);

/// The combiner of plain text: the glyph's texel times the primitive colour,
/// in colour and alpha, in both cycles.
const PLAIN_COMBINE: CombineMode = CombineMode::both(CombineCycle {
    color: ColorCombine {
        a: ColorA::Texel0,
        b: ColorB::Zero,
        c: ColorC::Primitive,
        d: ColorD::Zero,
    },
    alpha: AlphaCombine {
        a: AlphaTerm::Texel0,
        b: AlphaTerm::Zero,
        c: AlphaFactor::Primitive,
        d: AlphaTerm::Zero,
    },
});

/// The combiner of text with a gradient: in the first cycle the glyph's
/// texel times the gradient's texel (colour) and the glyph's alpha, in the
/// second the result times the primitive colour and alpha.
const GRADIENT_COMBINE: CombineMode = CombineMode {
    first: CombineCycle {
        color: ColorCombine {
            a: ColorA::Texel0,
            b: ColorB::Zero,
            c: ColorC::Texel1,
            d: ColorD::Zero,
        },
        alpha: AlphaCombine {
            a: AlphaTerm::Zero,
            b: AlphaTerm::Zero,
            c: AlphaFactor::Zero,
            d: AlphaTerm::Texel0,
        },
    },
    second: CombineCycle {
        color: ColorCombine {
            a: ColorA::Combined,
            b: ColorB::Zero,
            c: ColorC::Primitive,
            d: ColorD::Zero,
        },
        alpha: AlphaCombine {
            a: AlphaTerm::Combined,
            b: AlphaTerm::Zero,
            c: AlphaFactor::Primitive,
            d: AlphaTerm::Zero,
        },
    },
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reset_style_is_white_font_zero_and_scale_one() {
        let mut style = TextStyle::zeroed();
        style.shakiness = 1;
        style.gradient = 3;
        style.font = 2;
        style.reset();
        assert_eq!([style.red, style.green, style.blue, style.alpha], [255; 4]);
        assert_eq!(
            (style.shakiness, style.gradient, style.font, style.scale),
            (0, 0, 0, 1.0)
        );
    }

    #[test]
    fn the_setters_store_into_bytes() {
        let mut style = TextStyle::zeroed();
        style.set_color(-1, 2, -128);
        assert_eq!([style.red, style.green, style.blue], [0xFF, 2, 0x80]);
        style.set_font(0x104);
        style.set_alpha(0x1_FF);
        assert_eq!((style.font, style.alpha), (4, 0xFF));
        style.set_gradient_asset(0xC26);
        assert_eq!(style.gradient, 2);
        style.set_gradient_asset(0xC24);
        assert_eq!(style.gradient, 0);
    }

    #[test]
    fn the_glyph_loads_by_format() {
        let glyph = GlyphEntry {
            source_width: 10,
            source_height: 9,
            width: 9,
            height: 8,
            image_offset: 0,
        };
        let load = GlyphLoad::of_format(FORMAT_I4, &glyph, false).expect("I4");
        assert_eq!((load.image_width, load.line, load.load_right), (5, 1, 16));
        assert_eq!(load.render_size, PixelSize::Bits4);
        let load = GlyphLoad::of_format(FORMAT_RGBA32, &glyph, false).expect("RGBA32");
        assert_eq!((load.image_width, load.line, load.load_right), (10, 3, 32));
        assert!(GlyphLoad::of_format(FORMAT_CI8, &glyph, false).is_none());
        assert!(GlyphLoad::of_format(0x400, &glyph, true).is_none());
    }
}
