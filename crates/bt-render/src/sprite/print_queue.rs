//! The text print queue: strings queued with a position and the style
//! defaults of the moment, the control codes of the game's text format, and
//! the drawing of a character or an inline icon (`core2/1E8F430.c`, the text
//! part: 22 of its 23 functions; `func_800B7448`, which draws the whole queue,
//! is deferred).
//!
//! # What the original does
//!
//! A caller queues a string with [`PrintState::queue`]: the queue stores the
//! position, the string and a copy of the *defaults* (font, spacing, shaking,
//! background, gradient, scale and colour) that the default setters hold at
//! that moment. At the end of the frame the draw function (deferred) walks
//! the queue: for each entry it prepares the render state
//! ([`PrintState::prepare_entry`]), resets the per-string state
//! ([`PrintState::start_entry`]) and draws the characters one after the other
//! ([`PrintState::draw_character`]); then it clears the queue and resets the
//! defaults. A character is a glyph (a textured rectangle) or a control
//! code: `0xFD` starts an escape sequence ([`EscapeLetter`](super::text_codes::EscapeLetter)),
//! `0xFE` and `0xFF` set a marker. The sequences set the per-string state:
//! jitter on or off, the font, the alpha and the colour of what follows, and
//! the id and size of an inline icon, which the next character draws as a
//! sprite on the screen ([`PrintState::draw_icon`]). The gradient texture is
//! a strip of rows of increasing intensity ([`PrintState::fill_gradient`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800B5C10` | [`PrintState::glyph_image`] |
//! | `func_800B5C7C` | [`PrintState::fill_gradient`] |
//! | `func_800B5DD4` | [`PrintState::fill_default_gradient`] |
//! | `func_800B5DF4`, `func_800B5DFC` | [`PrintState::initialise`], [`PrintState::update`] (empty) |
//! | `func_800B5E04` | [`PrintState::free`] |
//! | `func_800B5E74` | [`PrintState::read_control_code`] |
//! | `func_800B5FE4` | [`PrintState::next_glyph`] |
//! | `func_800B60C0` | [`PrintState::draw_icon`] |
//! | `func_800B62CC` | [`PrintState::draw_character`] |
//! | `func_800B7174` | [`PrintState::start_entry`] |
//! | `func_800B71F4` | [`PrintState::prepare_entry`] |
//! | `func_800B798C` | [`PrintState::queue`] |
//! | `func_800B7A98` | [`PrintState::reset_defaults`] |
//! | `func_800B7ADC` | [`PrintState::set_default_alpha`] |
//! | `func_800B7AE8` | [`PrintState::set_default_background`] |
//! | `func_800B7B2C` | [`PrintState::set_default_gradient_y`] |
//! | `func_800B7B38` | [`PrintState::set_default_font`] |
//! | `func_800B7B44` | [`PrintState::set_default_jitter`] |
//! | `func_800B7B68` | [`PrintState::set_default_fixed_spacing`] |
//! | `func_800B7B8C` | [`PrintState::set_default_color`] |
//! | `func_800B7BA4` | [`PrintState::set_default_scale`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_80128180` (0x2C bytes, seen through nine structs) | [`PrintState`], passed in |
//! | `D_8012818F`, `D_80128190` to `D_80128194`, `D_80128198` | fields of the same block (the defaults) |
//! | `D_801281A4` | [`PrintState::red`] to [`PrintState::alpha`] (bytes +0x24 to +0x27 of the block) |
//! | `D_801281B0` | [`PrintState::gradient`] |
//!
//! # Equivalence decisions
//!
//! * **The queue is a `Vec` of entries**, created with the first string
//!   (the original's `vector_new(0x14, 8)` and the growth by five are
//!   memory only). The string of an entry is copied when it is queued; the
//!   original keeps the caller's pointer, and the callers' strings stay put
//!   until the draw.
//! * **The fields of the entry** that the original never sets keep the
//!   zeros of a new heap block (the game has stale bytes there).
//! * **The gradient strip** has [`GRADIENT_STRIP_BYTES`] bytes (8 rows of 32);
//!   the one caller fills 8 rows, and a count above 8 writes past the strip in
//!   the original: the port panics (G, latent). A count of 1 divides by zero:
//!   the console stops, and so does the port. The write-back of the data
//!   cache (`osWritebackDCache`) goes through [`PrintEnvironment`].
//! * **`func_800B5E74` is a state machine** over the bytes of the string: the
//!   mode (`unk1C`) says which argument byte comes next. It returns 1 for a
//!   byte it consumed, 0x21 for an ordinary byte, 0 for an escape letter it
//!   does not know.
//! * **A character without a glyph** (`func_800B5FE4`) is a space (the cursor
//!   moves by the font's width) or a control code; the function returns -1 for
//!   both and the character is not drawn.
//! * **Icons.** The icon's sprite comes from the cache ([`SpriteAssets`]);
//!   the sprite renderer draws it through its screen path
//!   (`bt_render::sprite::renderer`), the render state's perspective is on
//!   for the draw and the cache's reset follows.
//!
//! # Not ported here
//!
//! `func_800B7448`, which draws every queued string, waits for a stub keyed by
//! asset id or the asset cache run with its state in the case
//! (`mapping/deferred.toml`).
//!
//! # Verified, and what is not
//!
//! Every function but [`PrintState::queue`] is compared with the original in
//! the oracle. The queue's heap block holds pointers into the vector library's
//! own blocks (interior pointers and the caller's string pointer), which the
//! harness can neither express nor compare; its behaviour is covered by unit
//! tests.
//!
//! # Findings
//!
//! See `reports/porting/bt_render/sprite.md`.

use bt_assets::texture::FontHeader;
use bt_core::math::color::Rgba8;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::rng::Rng;

use crate::camera::aspect::WidescreenSetting;
use crate::camera::current::ViewContext;
use crate::gfx::display_list::{
    Address, AssetId, Command, CycleType, DisplayList, ImageFormat, PixelSize, StaticData,
    TexelCoord, TextureFilter, TextureLut, TileIndex, TileWrap,
};
use crate::gfx::render_state::{Combiner, RenderStateCache};

use super::SpriteAssets;
use super::bitmap_font::GlyphLoad;
use super::font::{FontTable, GlyphEntry};
use super::renderer::{DrawTarget, SpriteEnvironment, SpriteMatrices, SpriteRenderer};

/// The bytes of the gradient strip: 8 rows of 32.
pub const GRADIENT_STRIP_BYTES: usize = 0x100;

/// The width of a row of the gradient strip.
const GRADIENT_ROW_BYTES: usize = 0x20;

/// The rows the default gradient has.
const DEFAULT_GRADIENT_ROWS: i32 = 8;

/// The gradient-y value that means "no gradient".
pub const NO_GRADIENT: i16 = -0x7FFF;

/// What the print queue asks of the platform.
pub trait PrintEnvironment {
    /// Writes the data cache back to memory for `bytes` bytes of the gradient
    /// strip (libultra's `osWritebackDCache`).
    fn write_back_gradient(&mut self, bytes: usize);
}

/// One queued string (0x14 bytes).
#[derive(Debug, Clone, PartialEq)]
pub struct PrintEntry {
    /// The x position (+0).
    pub x: i16,
    /// The y position (+2).
    pub y: i16,
    /// The gradient's y position (+4), [`NO_GRADIENT`] for none.
    pub gradient_y: i16,
    /// The font, 4 bits of the halfword at +6.
    pub font: u8,
    /// Fixed spacing, 1 bit.
    pub fixed_spacing: bool,
    /// A filled box is drawn behind the string, 1 bit.
    pub background: bool,
    /// The glyphs shake, 1 bit.
    pub jitter: bool,
    /// The scale (+8).
    pub scale: f32,
    /// The string.
    pub string: Vec<u8>,
    /// The colour (+0x10).
    pub color: Rgba8,
}

/// The text print state (`D_80128180` and its neighbours).
#[derive(Debug, Clone, PartialEq)]
pub struct PrintState {
    /// The queue; `None` until the first string (+0).
    pub entries: Option<Vec<PrintEntry>>,
    /// Whether the entry being drawn has a usable font (+4).
    pub entry_font_ready: i32,
    /// The rows of the gradient minus one (+8).
    pub gradient_rows: i32,
    /// The default colour of queued strings: red, green, blue, alpha (+0xC).
    pub default_color: Rgba8,
    /// The default background flag (+0x10).
    pub default_background: u8,
    /// The default font (+0x11).
    pub default_font: u8,
    /// The default fixed-spacing flag (+0x12).
    pub default_fixed_spacing: u8,
    /// The default jitter flag (+0x13).
    pub default_jitter: u8,
    /// The default gradient y (+0x14).
    pub default_gradient_y: i16,
    /// The default scale (+0x18).
    pub default_scale: f32,
    /// What the next byte of the string is: 0 a character, 1 the letter of an
    /// escape sequence, 2 to 4 the colour bytes, 5 the alpha, 6 to 8 the icon
    /// (+0x1C).
    pub mode: u8,
    /// The marker `0xFE` (1) or `0xFF` (2) set (+0x1D).
    pub marker: u8,
    /// The glyphs of the string shake (+0x1E).
    pub jitter: u8,
    /// The string's first character has been centred (+0x1F).
    pub centered: u8,
    /// The font of the string (+0x20).
    pub font: u8,
    /// Fixed spacing for the string (+0x21).
    pub fixed_spacing: u8,
    /// The gradient's y for the string (+0x22).
    pub gradient_y: i16,
    /// The red of the string's colour (+0x24).
    pub red: u8,
    /// The green (+0x25).
    pub green: u8,
    /// The blue (+0x26).
    pub blue: u8,
    /// The alpha (+0x27).
    pub alpha: u8,
    /// The sprite id of the icon of the next character (+0x28).
    pub icon_id: i16,
    /// The icon's size plus one, 0 for none (+0x2A).
    pub icon_size: i16,
    /// The gradient strip (`D_801281B0`).
    pub gradient: [u8; GRADIENT_STRIP_BYTES],
}

impl PrintState {
    /// A block of zeros (the original's bss).
    pub const fn zeroed() -> PrintState {
        PrintState {
            entries: None,
            entry_font_ready: 0,
            gradient_rows: 0,
            default_color: Rgba8 {
                r: 0,
                g: 0,
                b: 0,
                a: 0,
            },
            default_background: 0,
            default_font: 0,
            default_fixed_spacing: 0,
            default_jitter: 0,
            default_gradient_y: 0,
            default_scale: 0.0,
            mode: 0,
            marker: 0,
            jitter: 0,
            centered: 0,
            font: 0,
            fixed_spacing: 0,
            gradient_y: 0,
            red: 0,
            green: 0,
            blue: 0,
            alpha: 0,
            icon_id: 0,
            icon_size: 0,
            gradient: [0; GRADIENT_STRIP_BYTES],
        }
    }

    /// The glyph `glyph_id` of `font`: its entry, the pixel format flags of
    /// the sheet and the offset of the glyph's pixels from the sheet's start
    /// (`func_800B5C10`).
    ///
    /// # Panics
    ///
    /// If the font has no sheet (the original reads at address 0).
    #[doc(alias = "func_800B5C10")]
    pub fn glyph_image(
        fonts: &mut FontTable,
        assets: &mut impl SpriteAssets,
        font: i32,
        glyph_id: i32,
    ) -> (GlyphEntry, i32, i32) {
        let sheet = fonts
            .texture(font, assets)
            .expect("the font's sheet is loaded: the original reads at address 0");
        let header = FontHeader::parse(&sheet.bytes()).expect("a font sheet holds its header");
        let glyph = GlyphEntry::read(&sheet, glyph_id);
        let format = i32::from(header.format_flags());
        let image = glyph.image_offset.wrapping_add(header.data_base_offset());
        (glyph, format, image)
    }

    /// Fills the gradient strip with `count` rows ramping from 0 to 255
    /// (`func_800B5C7C`) and writes the data cache back.
    ///
    /// # Panics
    ///
    /// For a count of 1 (the console stops on the division by zero) and for
    /// a count above 8 (the original writes past the strip).
    #[doc(alias = "func_800B5C7C")]
    pub fn fill_gradient(&mut self, environment: &mut impl PrintEnvironment, count: i32) {
        self.gradient_rows = count.wrapping_sub(1);
        let mut row = 0;
        while row < count {
            let start = row as usize * GRADIENT_ROW_BYTES;
            let value = (row.wrapping_mul(0xFF) / self.gradient_rows) as u8;
            self.gradient[start..start + GRADIENT_ROW_BYTES].fill(value);
            row += 1;
        }
        environment.write_back_gradient(count as usize * GRADIENT_ROW_BYTES);
    }

    /// Fills the gradient strip with its 8 rows (`func_800B5DD4`).
    #[doc(alias = "func_800B5DD4")]
    pub fn fill_default_gradient(&mut self, environment: &mut impl PrintEnvironment) {
        self.fill_gradient(environment, DEFAULT_GRADIENT_ROWS);
    }

    /// The initialisation hook of the map set-up: empty (`func_800B5DF4`).
    #[doc(alias = "func_800B5DF4")]
    pub fn initialise(&mut self) {}

    /// The update hook: empty (`func_800B5DFC`).
    #[doc(alias = "func_800B5DFC")]
    pub fn update(&mut self) {}

    /// Frees the queue (`func_800B5E04`).
    #[doc(alias = "func_800B5E04")]
    pub fn free(&mut self) {
        self.entries = None;
    }

    /// Reads one byte of a string as the state machine of the control codes
    /// does (`func_800B5E74`): 1 if the byte was part of a control code, 0x21
    /// for an ordinary character, 0 for an escape letter that is unknown.
    #[doc(alias = "func_800B5E74")]
    pub fn read_control_code(&mut self, letter: u8) -> i32 {
        let mode = self.mode;
        self.mode = 0;
        match mode {
            2 => {
                self.red = letter;
                self.mode = 3;
            }
            3 => {
                self.green = letter;
                self.mode = 4;
            }
            4 => self.blue = letter,
            5 => self.alpha = letter,
            6 => {
                self.icon_id = i16::from(letter);
                self.mode = 7;
            }
            7 => {
                self.icon_id |= (u16::from(letter) << 8) as i16;
                self.mode = 8;
            }
            8 => self.icon_size = i16::from(letter),
            1 => match letter {
                b'l' => self.jitter = 0,
                b'h' => self.jitter = 1,
                b'j' => {
                    self.font = 2;
                    self.marker = 0;
                }
                b'a' => self.mode = 5,
                b'c' => self.mode = 2,
                b'i' => self.mode = 6,
                b'p' => {}
                _ => return 0,
            },
            _ => match letter {
                0xFD => self.mode = 1,
                0xFE => self.marker = 1,
                0xFF => self.marker = 2,
                _ => return 0x21,
            },
        }
        1
    }

    /// The glyph of a character, or -1 (`func_800B5FE4`): outside a control
    /// code the font's glyph if there is one; a space moves the cursor by the
    /// font's width times `scale`; anything else goes to the control code
    /// state machine, and the character is not drawn.
    ///
    /// # Panics
    ///
    /// As [`FontTable::glyph_index`] for a font above 3.
    #[doc(alias = "func_800B5FE4")]
    pub fn next_glyph(&mut self, fonts: &FontTable, ch: u8, cursor_x: &mut f32, scale: f32) -> i32 {
        if self.mode == 0 {
            let font = i32::from(self.font);
            let glyph = fonts.glyph_index(font, i32::from(ch));
            if glyph != -1 {
                return glyph;
            }
            if ch == 0x20 {
                let advance = if self.fixed_spacing != 0 {
                    i32::from(fonts.default_width(font))
                } else {
                    fonts.scaled_default_width(font)
                };
                *cursor_x += advance as f32 * scale;
                return -1;
            }
        }
        self.read_control_code(ch);
        -1
    }

    /// Resets the per-string state from the entry about to be drawn
    /// (`func_800B7174`).
    #[doc(alias = "func_800B7174")]
    pub fn start_entry(&mut self, entry: &PrintEntry) {
        self.centered = 0;
        self.mode = 0;
        self.marker = 0;
        self.font = entry.font;
        self.gradient_y = entry.gradient_y;
        self.fixed_spacing = u8::from(entry.fixed_spacing);
        self.jitter = u8::from(entry.jitter);
        self.icon_size = 0;
        self.icon_id = 0;
        self.red = entry.color.r;
        self.green = entry.color.g;
        self.blue = entry.color.b;
        self.alpha = entry.color.a;
    }

    /// The current colour (`D_801281A4`).
    pub fn current_color(&self) -> Rgba8 {
        Rgba8::new(self.red, self.green, self.blue, self.alpha)
    }

    /// Sets the render state for an entry's font: the texture filter, the
    /// cycle type and combiner of the gradient or its absence, the colour and
    /// the look-up table of an indexed font (`func_800B71F4`).
    ///
    /// # Panics
    ///
    /// If the font has no sheet.
    #[doc(alias = "func_800B71F4")]
    pub fn prepare_entry(
        entry: &PrintEntry,
        list: &mut DisplayList,
        cache: &mut RenderStateCache,
        fonts: &mut FontTable,
        assets: &mut impl SpriteAssets,
    ) {
        cache.set_texture_filter(
            list,
            if entry.font == 1 {
                TextureFilter::Bilerp
            } else {
                TextureFilter::Point
            },
        );
        if entry.gradient_y != NO_GRADIENT {
            cache.set_cycle_type(list, CycleType::TwoCycle);
            cache.set_combiner(list, Combiner::TwoTexturesTimesPrimitive);
        } else {
            cache.set_cycle_type(list, CycleType::OneCycle);
            cache.set_combiner(list, Combiner::TextureTimesPrimitive);
        }
        cache.set_prim_color(list, entry.color);
        let font = i32::from(entry.font);
        let sheet = fonts
            .texture(font, assets)
            .expect("the font's sheet is loaded: the original reads at address 0");
        let header = FontHeader::parse(&sheet.bytes()).expect("a font sheet holds its header");
        let format = i32::from(header.format_flags());
        if format & 5 != 0 {
            let palette = Address::Asset {
                asset: AssetId(u32::from(
                    fonts.fonts[font as usize].descriptor.asset_id as u16,
                )),
                offset: header.data_base_offset(),
            };
            cache.set_texture_lut(list, TextureLut::Rgba16);
            let colors = if format & 1 != 0 { 15 } else { 255 };
            list.push(Command::SetTextureImage {
                format: ImageFormat::Rgba,
                size: PixelSize::Bits16,
                width: 1,
                image: palette,
            });
            list.push(Command::TileSync);
            list.push(Command::SetTile {
                format: ImageFormat::Rgba,
                size: PixelSize::Bits4,
                line: 0,
                memory_offset: 256,
                tile: TileIndex::LOAD,
                palette: 0,
                t: TileWrap::default(),
                s: TileWrap::default(),
            });
            list.push(Command::LoadSync);
            list.push(Command::LoadTlut {
                tile: TileIndex::LOAD,
                count: colors,
            });
            list.push(Command::PipeSync);
        } else {
            cache.set_texture_lut(list, TextureLut::None);
        }
    }

    /// Queues a string at (`x`, `y`) with the current defaults
    /// (`func_800B798C`); nothing for no string.
    #[doc(alias = "func_800B798C")]
    pub fn queue(&mut self, x: i32, y: i32, string: Option<&[u8]>) {
        let Some(string) = string else {
            return;
        };
        let entries = self.entries.get_or_insert_with(|| Vec::with_capacity(8));
        entries.push(PrintEntry {
            x: x as i16,
            y: y as i16,
            gradient_y: self.default_gradient_y,
            font: self.default_font & 0xF,
            fixed_spacing: self.default_fixed_spacing & 1 != 0,
            background: self.default_background & 1 != 0,
            jitter: self.default_jitter & 1 != 0,
            scale: self.default_scale,
            string: string.to_vec(),
            color: self.default_color,
        });
    }

    /// Resets the defaults: white, font 0, no jitter, no gradient, scale 1,
    /// no background, proportional spacing (`func_800B7A98`).
    #[doc(alias = "func_800B7A98")]
    pub fn reset_defaults(&mut self) {
        self.default_color = Rgba8::new(0xFF, 0xFF, 0xFF, 0xFF);
        self.default_jitter = 0;
        self.default_background = 0;
        self.default_fixed_spacing = 0;
        self.default_font = 0;
        self.default_gradient_y = NO_GRADIENT;
        self.default_scale = 1.0;
    }

    /// Sets the default alpha, the low byte of `alpha` (`func_800B7ADC`).
    #[doc(alias = "func_800B7ADC")]
    pub fn set_default_alpha(&mut self, alpha: i32) {
        self.default_color.a = alpha as u8;
    }

    /// Sets the default background flag; turning it on also turns fixed
    /// spacing on (`func_800B7AE8`).
    #[doc(alias = "func_800B7AE8")]
    pub fn set_default_background(&mut self, enabled: i32) {
        self.default_background = u8::from(enabled != 0);
        if enabled != 0 {
            self.set_default_fixed_spacing(1);
        }
    }

    /// Sets the default gradient y, the low 16 bits (`func_800B7B2C`).
    #[doc(alias = "func_800B7B2C")]
    pub fn set_default_gradient_y(&mut self, gradient_y: i32) {
        self.default_gradient_y = gradient_y as i16;
    }

    /// Sets the default font, the low byte (`func_800B7B38`).
    #[doc(alias = "func_800B7B38")]
    pub fn set_default_font(&mut self, font: i32) {
        self.default_font = font as u8;
    }

    /// Sets the default jitter flag (`func_800B7B44`).
    #[doc(alias = "func_800B7B44")]
    pub fn set_default_jitter(&mut self, enabled: i32) {
        self.default_jitter = u8::from(enabled != 0);
    }

    /// Sets the default fixed-spacing flag (`func_800B7B68`).
    #[doc(alias = "func_800B7B68")]
    pub fn set_default_fixed_spacing(&mut self, enabled: i32) {
        self.default_fixed_spacing = u8::from(enabled != 0);
    }

    /// Sets the default colour, the low bytes of the channels
    /// (`func_800B7B8C`).
    #[doc(alias = "func_800B7B8C")]
    pub fn set_default_color(&mut self, r: i32, g: i32, b: i32) {
        self.default_color.r = r as u8;
        self.default_color.g = g as u8;
        self.default_color.b = b as u8;
    }

    /// Sets the default scale (`func_800B7BA4`).
    #[doc(alias = "func_800B7BA4")]
    pub fn set_default_scale(&mut self, scale: f32) {
        self.default_scale = scale;
    }

    /// Draws the inline icon the control codes set up, at the cursor, and
    /// moves the cursor past it (`func_800B60C0`): the sprite as a screen
    /// sprite of its own size with the string's colour and alpha, with the
    /// perspective on for the draw.
    ///
    /// # Panics
    ///
    /// If the cache cannot load the sprite, and as
    /// [`SpriteRenderer::draw_screen_sprite`].
    #[doc(alias = "func_800B60C0")]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_icon<M: SpriteMatrices>(
        &mut self,
        target: &mut DrawTarget<'_, M>,
        renderer: &mut SpriteRenderer,
        projection: &mut ViewContext,
        widescreen: &WidescreenSetting,
        environment: &mut impl SpriteEnvironment,
        cache: &mut RenderStateCache,
        assets: &mut impl SpriteAssets,
        rng: &mut Rng,
        cursor_x: &mut f32,
        cursor_y: &mut f32,
        scale: f32,
    ) {
        let data = assets
            .asset(i32::from(self.icon_id))
            .expect("the icon's sprite is loaded: the original reads at address 0");
        let sprite = super::SpriteAsset::new(AssetId(self.icon_id as u16 as u32), data);
        let (width, height) = sprite.header().icon_size();
        let quarter_width = width / 4;
        let quarter_height = height / 4;
        if self.centered == 0 {
            *cursor_x -= quarter_width as f32 * 0.5_f32 * scale;
            self.centered = 1;
        }
        let mut x = *cursor_x;
        let mut y = *cursor_y;
        if self.jitter != 0 {
            x += rng.next_float_in(-1.0, 1.0) * scale;
            y += rng.next_float_in(-1.0, 1.0) * scale;
        }
        y -= quarter_height as f32 * 0.5_f32 * scale;
        let position = [
            truncate_to_i32(x * 4.0_f32),
            truncate_to_i32(y * 4.0_f32),
            0,
        ];
        renderer.set_alpha(i32::from(self.alpha));
        renderer.set_primitive_color(
            i32::from(self.red),
            i32::from(self.green),
            i32::from(self.blue),
        );
        renderer.set_size(width, height);
        renderer.set_scale(scale);
        cache.set_texture_perspective(target.list, true);
        renderer.draw_screen_sprite(
            target,
            projection,
            widescreen,
            environment,
            &sprite,
            i32::from(self.icon_size) - 1,
            &position,
        );
        *cursor_x += quarter_width as f32 * scale;
        cache.reset();
        cache.set_texture_perspective(target.list, false);
        self.icon_id = 0;
        self.icon_size = 0;
    }

    /// Draws one character of the string at the cursor, and moves the cursor
    /// (`func_800B62CC`): an inline icon if the control codes set one up,
    /// else the glyph as a textured rectangle with the gradient strip if the
    /// string has a gradient.
    ///
    /// # Panics
    ///
    /// As [`PrintState::draw_icon`], [`PrintState::glyph_image`] and where the
    /// console stops in a conversion of a position.
    #[doc(alias = "func_800B62CC")]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_character<M: SpriteMatrices>(
        &mut self,
        target: &mut DrawTarget<'_, M>,
        renderer: &mut SpriteRenderer,
        projection: &mut ViewContext,
        widescreen: &WidescreenSetting,
        environment: &mut impl SpriteEnvironment,
        cache: &mut RenderStateCache,
        fonts: &mut FontTable,
        assets: &mut impl SpriteAssets,
        rng: &mut Rng,
        ch: u8,
        cursor_x: &mut f32,
        cursor_y: &mut f32,
        scale: f32,
    ) {
        let glyph_id = self.next_glyph(fonts, ch, cursor_x, scale);
        if self.icon_id != 0 && self.icon_size != 0 {
            self.draw_icon(
                target,
                renderer,
                projection,
                widescreen,
                environment,
                cache,
                assets,
                rng,
                cursor_x,
                cursor_y,
                scale,
            );
            self.entry_font_ready = fonts.is_loaded(i32::from(self.font), assets);
            return;
        }
        if glyph_id < 0 {
            return;
        }
        let list = &mut *target.list;
        cache.set_prim_color(list, self.current_color());
        let font = i32::from(self.font);
        let (glyph, format, image_offset) = PrintState::glyph_image(fonts, assets, font, glyph_id);
        let advance = if self.fixed_spacing != 0 {
            f32::from(fonts.default_width(font))
        } else {
            f32::from(glyph.width)
        };
        if self.centered == 0 {
            *cursor_x -= advance * 0.5_f32 * scale;
            self.centered = 1;
        }
        let mut draw_x = *cursor_x;
        let mut draw_y = *cursor_y;
        if self.jitter != 0 {
            draw_x += rng.next_float_in(-1.0, 1.0) * scale;
            draw_y += rng.next_float_in(-1.0, 1.0) * scale;
        }
        let base_y = draw_y;
        draw_x += (advance - f32::from(glyph.width)) * 0.5_f32 * scale;
        draw_y -= f32::from(glyph.source_height) * 0.5_f32 * scale;
        let asset = AssetId(u32::from(
            fonts.fonts[font as usize].descriptor.asset_id as u16,
        ));
        let image = Address::Asset {
            asset,
            offset: image_offset,
        };
        if let Some(load) = GlyphLoad::of_format(format, &glyph, true) {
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
        if self.gradient_y != NO_GRADIENT {
            let columns = i32::from(glyph.width);
            let mut dst_offset =
                truncate_to_i32((f32::from(self.gradient_y) - base_y) - self.gradient_rows as f32);
            let mut src_start = dst_offset.wrapping_neg();
            if src_start < 0 {
                src_start = 0;
            }
            if self.gradient_rows < src_start {
                src_start = self.gradient_rows;
            }
            if dst_offset < 0 {
                dst_offset = 0;
            }
            let line = ((columns + 8) >> 3) as u16;
            list.push(Command::SetTextureImage {
                format: ImageFormat::Intensity,
                size: PixelSize::Bits8,
                width: 32,
                image: Address::Static(StaticData::TextGradientStrip),
            });
            list.push(Command::SetTile {
                format: ImageFormat::Intensity,
                size: PixelSize::Bits8,
                line,
                memory_offset: 0x100,
                tile: TileIndex::new(7),
                palette: 0,
                t: TileWrap::CLAMP,
                s: TileWrap::CLAMP,
            });
            list.push(Command::LoadSync);
            list.push(Command::LoadTile {
                tile: TileIndex::new(7),
                left: TexelCoord::from_texels(0),
                top: TexelCoord::from_texels(src_start),
                right: TexelCoord::from_texels(columns),
                bottom: TexelCoord::from_texels(self.gradient_rows),
            });
            list.push(Command::PipeSync);
            list.push(Command::SetTile {
                format: ImageFormat::Intensity,
                size: PixelSize::Bits8,
                line,
                memory_offset: 0x100,
                tile: TileIndex::new(1),
                palette: 0,
                t: TileWrap::CLAMP,
                s: TileWrap::CLAMP,
            });
            list.push(Command::SetTileSize {
                tile: TileIndex::new(1),
                left: TexelCoord::from_texels(0),
                top: TexelCoord::from_texels(src_start.wrapping_add(dst_offset)),
                right: TexelCoord::from_texels(columns),
                bottom: TexelCoord::from_texels(self.gradient_rows.wrapping_add(dst_offset)),
            });
        }
        let step = truncate_to_i32(1024.0_f32 / scale);
        list.push(Command::scissored_texture_rectangle(
            truncate_to_i32(draw_x * 4.0_f32),
            truncate_to_i32(draw_y * 4.0_f32),
            truncate_to_i32((draw_x + f32::from(glyph.width) * scale) * 4.0_f32),
            truncate_to_i32((draw_y + f32::from(glyph.height) * scale) * 4.0_f32),
            TileIndex::RENDER,
            0,
            0,
            step,
            step,
        ));
        *cursor_x += advance * scale;
        cache.request_pipe_sync();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Writes(Vec<usize>);

    impl PrintEnvironment for Writes {
        fn write_back_gradient(&mut self, bytes: usize) {
            self.0.push(bytes);
        }
    }

    fn defaults() -> PrintState {
        let mut state = PrintState::zeroed();
        state.reset_defaults();
        state
    }

    #[test]
    fn the_defaults_are_white_and_plain() {
        let state = defaults();
        assert_eq!(state.default_color, Rgba8::new(255, 255, 255, 255));
        assert_eq!(state.default_gradient_y, NO_GRADIENT);
        assert_eq!(state.default_scale, 1.0);
        assert_eq!((state.default_font, state.default_jitter), (0, 0));
    }

    #[test]
    fn a_background_turns_fixed_spacing_on() {
        let mut state = defaults();
        state.set_default_background(5);
        assert_eq!(state.default_background, 1);
        assert_eq!(state.default_fixed_spacing, 1);
        state.set_default_background(0);
        assert_eq!(state.default_background, 0);
        assert_eq!(state.default_fixed_spacing, 1);
    }

    #[test]
    fn the_setters_keep_the_low_bits() {
        let mut state = defaults();
        state.set_default_alpha(0x1_80);
        state.set_default_color(0x101, 0x202, -1);
        state.set_default_font(0x103);
        state.set_default_gradient_y(0x1_0005);
        assert_eq!(state.default_color, Rgba8::new(1, 2, 255, 0x80));
        assert_eq!(state.default_font, 3);
        assert_eq!(state.default_gradient_y, 5);
    }

    #[test]
    fn a_queued_string_keeps_the_defaults_of_the_moment() {
        let mut state = defaults();
        state.set_default_font(1);
        state.set_default_jitter(1);
        state.queue(10, -20, Some(b"ab"));
        state.set_default_font(2);
        state.queue(1, 2, Some(b"c"));
        state.queue(3, 4, None);
        let entries = state.entries.as_ref().expect("a queue");
        assert_eq!(entries.len(), 2);
        assert_eq!((entries[0].x, entries[0].y, entries[0].font), (10, -20, 1));
        assert!(entries[0].jitter && !entries[0].background);
        assert_eq!(entries[0].string, b"ab");
        assert_eq!(entries[1].font, 2);
        state.free();
        assert!(state.entries.is_none());
    }

    #[test]
    fn no_string_makes_no_queue() {
        let mut state = defaults();
        state.queue(0, 0, None);
        assert!(state.entries.is_none());
    }

    #[test]
    fn the_gradient_ramps_from_zero_to_255() {
        let mut state = defaults();
        let mut writes = Writes(Vec::new());
        state.fill_default_gradient(&mut writes);
        assert_eq!(state.gradient_rows, 7);
        assert_eq!(state.gradient[0], 0);
        assert_eq!(state.gradient[0x1F], 0);
        assert_eq!(state.gradient[0x20], 36);
        assert_eq!(state.gradient[0xE0], 255);
        assert_eq!(writes.0, [0x100]);
        state.fill_gradient(&mut writes, 3);
        assert_eq!(state.gradient_rows, 2);
        assert_eq!(state.gradient[0x20], 127);
        assert_eq!(state.gradient[0x40], 255);
        assert_eq!(writes.0, [0x100, 0x60]);
    }

    #[test]
    #[should_panic]
    fn a_gradient_of_one_row_divides_by_zero() {
        defaults().fill_gradient(&mut Writes(Vec::new()), 1);
    }

    #[test]
    fn the_control_codes_set_the_string_state() {
        let mut state = defaults();
        let bytes = [
            0xFD, b'c', 10, 20, 30, 0xFD, b'a', 99, 0xFD, b'i', 0x59, 0x0B, 4, 0xFD, b'h',
        ];
        for byte in bytes {
            assert_eq!(state.read_control_code(byte), 1);
        }
        assert_eq!(state.current_color(), Rgba8::new(10, 20, 30, 99));
        assert_eq!((state.icon_id, state.icon_size), (0x0B59, 4));
        assert_eq!(state.jitter, 1);
        assert_eq!(state.mode, 0);
    }

    #[test]
    fn an_unknown_letter_and_an_ordinary_byte_are_told_apart() {
        let mut state = defaults();
        assert_eq!(state.read_control_code(b'x'), 0x21);
        assert_eq!(state.read_control_code(0xFD), 1);
        assert_eq!(state.read_control_code(b'x'), 0);
        assert_eq!(state.mode, 0);
        assert_eq!(state.read_control_code(0xFE), 1);
        assert_eq!(state.marker, 1);
        assert_eq!(state.read_control_code(0xFF), 1);
        assert_eq!(state.marker, 2);
        state.read_control_code(0xFD);
        state.read_control_code(b'j');
        assert_eq!((state.font, state.marker), (2, 0));
    }

    #[test]
    fn an_entry_resets_the_string_state() {
        let mut state = defaults();
        state.mode = 3;
        state.icon_id = 7;
        state.icon_size = 2;
        state.centered = 1;
        state.queue(0, 0, Some(b"a"));
        let entry = state.entries.clone().expect("a queue").remove(0);
        state.start_entry(&entry);
        assert_eq!(
            (state.mode, state.icon_id, state.icon_size, state.centered),
            (0, 0, 0, 0)
        );
        assert_eq!(state.current_color(), Rgba8::new(255, 255, 255, 255));
        assert_eq!(state.gradient_y, NO_GRADIENT);
    }
}
