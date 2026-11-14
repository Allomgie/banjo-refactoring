//! The text print queue: strings queued with a position and the style
//! defaults of the moment, the control codes of the game's text format, and
//! the drawing of a character or an inline icon and of the whole queue
//! (`core2/1E8F430.c`, the text part: all 23 of its functions).
//!
//! # What the original does
//!
//! A caller queues a string with [`PrintState::queue`]: the queue stores the
//! position, the string and a copy of the *defaults* (font, spacing, shaking,
//! background, gradient, scale and colour) that the default setters hold at
//! that moment. At the end of the frame the draw function
//! ([`PrintState::draw_queue`]) walks the queue: for each entry it prepares the render state
//! ([`prepare_entry`]), resets the per-string state
//! ([`PrintState::start_entry`]) and draws the characters one after the other
//! ([`PrintState::draw_character`]); then it clears the queue and resets the
//! defaults. A character is a glyph (a textured rectangle) or a control
//! code: [`ESCAPE`] starts an escape sequence ([`EscapeLetter`]),
//! [`MARKER_LOW`] and [`MARKER_HIGH`] set a marker. The sequences set the
//! per-string state: jitter on or off, the font, the alpha and the colour of
//! what follows, and the id and size of an inline icon, which the next
//! character draws as a sprite on the screen ([`PrintState::draw_icon`]). The
//! gradient texture is a strip of rows of increasing intensity
//! ([`PrintState::fill_gradient`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800B5C10` | [`glyph_image`] |
//! | `func_800B5C7C` | [`PrintState::fill_gradient`] |
//! | `func_800B5DD4` | [`PrintState::fill_default_gradient`] |
//! | `func_800B5DF4`, `func_800B5DFC` | [`PrintState::initialise`], [`PrintState::update`] (empty) |
//! | `func_800B5E04` | [`PrintState::free`] |
//! | `func_800B5E74` | [`PrintState::read_control_code`] |
//! | `func_800B5FE4` | [`PrintState::next_glyph`] |
//! | `func_800B60C0` | [`PrintState::draw_icon`] |
//! | `func_800B62CC` | [`PrintState::draw_character`] |
//! | `func_800B7174` | [`PrintState::start_entry`] |
//! | `func_800B71F4` | [`prepare_entry`] |
//! | `func_800B7448` | [`PrintState::draw_queue`] |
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
//! * **The flags of the block are bools.** The original stores 0 or 1 in
//!   them (the setters test their argument against 0).
//! * **The gradient strip** has [`GRADIENT_STRIP_BYTES`] bytes (8 rows of 32);
//!   the one caller fills 8 rows, and a count above 8 writes past the strip in
//!   the original: the port panics (G, latent). A count of 1 divides by zero:
//!   the console stops, and so does the port. A count of 0 or below fills no
//!   row and passes its negative size on to the write-back of the data cache
//!   (`osWritebackDCache`), which goes through [`PrintEnvironment`].
//! * **`func_800B5E74` is a state machine** over the bytes of the string: the
//!   mode (`unk1C`, [`ParseMode`]) says which argument byte comes next. It
//!   returns 1 for a byte it consumed, 0x21 for an ordinary byte, 0 for an
//!   escape letter it does not know; the port returns a [`Consumed`], and the
//!   oracle adapter makes the numbers.
//! * **A character without a glyph** (`func_800B5FE4`) is a space (the cursor
//!   moves by the font's width) or a control code; the function returns -1 for
//!   both and the character is not drawn; the port returns `None`.
//! * **Icons.** The icon's sprite comes from the cache ([`SpriteAssets`]);
//!   the sprite renderer draws it through its screen path
//!   (`bt_render::sprite::renderer`), the render state's perspective is on
//!   for the draw and the cache's reset follows.
//! * **The cursor** of the draw is a [`TextCursor`] the caller passes by
//!   reference: the console stops at a conversion of a position with the
//!   cursor moved as far as it got, and the caller sees that cursor.
//!
//! * **The draw of the queue** (wave 3 tail). The characters of a string run
//!   to its terminator, and on while a marker or an unfinished control code
//!   is pending: the original then reads the bytes behind the terminator
//!   (the callers' strings are closed); the port holds the string without
//!   them and panics there (G, latent). The queue is emptied by clearing the
//!   `Vec`; the vector keeps its room in the original and the port's
//!   capacity is not behaviour. The colour of the background box is the
//!   first four bytes of the initialised data `D_8011A620` (ROM content,
//!   R-1.10): the owner reads it and passes it to the draw. The background
//!   rectangle is the decomp's scissored fill (`gDPScisFillRectangle`, whole
//!   pixels, no coordinate below 0): its position is converted as an
//!   unsigned integer after the test against 0, and wraps in 10 bits.
//!
//! # Verified, and what is not
//!
//! Every function but [`PrintState::queue`] is compared with the original in
//! the oracle (the draw of the queue on queues the test builds, as the
//! vector's header holds pointers into itself). The queue's heap block holds pointers into the vector library's
//! own blocks (interior pointers and the caller's string pointer), which the
//! harness can neither express nor compare; its behaviour is covered by unit
//! tests.
//!
//! # Findings
//!
//! See `reports/porting/bt_render/sprite.md`.

use bt_assets::texture::FontHeader;
use bt_core::math::color::Rgba8;
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::math::rng::Rng;

use crate::camera::aspect::WidescreenSetting;
use crate::camera::current::ViewContext;
use crate::gfx::display_list::{
    Address, AssetId, Command, CycleType, DisplayList, ImageFormat, PixelSize, ScreenCoord,
    StaticData, TexelCoord, TextureFilter, TextureLut, TileIndex, TileWrap,
};
use crate::gfx::render_state::{Combiner, RenderStateCache};

use super::SpriteAssets;
use super::bitmap_font::GlyphLoad;
use super::font::{FontTable, GlyphEntry};
use super::frame_texture::{palette_colors, push_palette_load};
use super::renderer::{DrawTarget, SpriteEnvironment, SpriteMatrices, SpriteRenderer};
use super::text_codes::{ESCAPE, EscapeLetter, MARKER_HIGH, MARKER_LOW};

/// The bytes of the gradient strip: 8 rows of 32.
pub const GRADIENT_STRIP_BYTES: usize = 0x100;

/// The width of a row of the gradient strip.
const GRADIENT_ROW_BYTES: usize = 0x20;

/// The rows the default gradient has.
const DEFAULT_GRADIENT_ROWS: i32 = 8;

/// Where the gradient strip lies in texture memory, in 64-bit words.
const GRADIENT_TEXTURE_MEMORY: u16 = 0x100;

/// The tile the glyph is drawn with together with the gradient (the glyph
/// is [`TileIndex::RENDER`]).
const GRADIENT_TILE: TileIndex = TileIndex::new(1);

/// The gradient-y value that means "no gradient".
pub const NO_GRADIENT: i16 = -0x7FFF;

/// The font the escape letter [`EscapeLetter::SelectFont2`] selects.
const ESCAPE_FONT: u8 = 2;

/// What the print queue asks of the platform.
pub trait PrintEnvironment {
    /// Writes the data cache back to memory for `bytes` bytes of the gradient
    /// strip (libultra's `osWritebackDCache`; the size is signed as the
    /// original passes it).
    fn write_back_gradient(&mut self, bytes: i32);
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

/// What the next byte of a string is to the control-code parser (the mode
/// byte at +0x1C).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum ParseMode {
    /// A character, or the start of a control code.
    #[default]
    Text = 0,
    /// The letter of an escape sequence.
    Letter = 1,
    /// The red of a colour.
    Red = 2,
    /// The green of a colour.
    Green = 3,
    /// The blue of a colour.
    Blue = 4,
    /// The alpha.
    Alpha = 5,
    /// The low byte of an icon's sprite id.
    IconLow = 6,
    /// The high byte of an icon's sprite id.
    IconHigh = 7,
    /// The icon's size plus one.
    IconSize = 8,
}

impl ParseMode {
    /// The mode of a byte; `None` for a byte the original never stores.
    pub fn from_byte(byte: u8) -> Option<ParseMode> {
        Some(match byte {
            0 => ParseMode::Text,
            1 => ParseMode::Letter,
            2 => ParseMode::Red,
            3 => ParseMode::Green,
            4 => ParseMode::Blue,
            5 => ParseMode::Alpha,
            6 => ParseMode::IconLow,
            7 => ParseMode::IconHigh,
            8 => ParseMode::IconSize,
            _ => return None,
        })
    }
}

/// The marker a string set (the byte at +0x1D).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Marker {
    /// No marker.
    #[default]
    None = 0,
    /// [`MARKER_LOW`] was read.
    Low = 1,
    /// [`MARKER_HIGH`] was read.
    High = 2,
}

impl Marker {
    /// The marker of a byte; `None` for a byte the original never stores.
    pub fn from_byte(byte: u8) -> Option<Marker> {
        match byte {
            0 => Some(Marker::None),
            1 => Some(Marker::Low),
            2 => Some(Marker::High),
            _ => None,
        }
    }
}

/// What [`PrintState::read_control_code`] did with a byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Consumed {
    /// The byte was part of a control code (the original returns 1).
    ControlCode,
    /// An ordinary character (0x21).
    Ordinary,
    /// An escape letter the parser does not know (0).
    UnknownLetter,
}

/// The pen of a string being drawn: where the next character goes, and the
/// string's scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextCursor {
    /// The x position.
    pub x: f32,
    /// The y position.
    pub y: f32,
    /// The scale of the string.
    pub scale: f32,
}

/// What the drawing of a character works with besides the print state.
pub struct TextDraw<'a, 'b, M: SpriteMatrices, E: SpriteEnvironment, A: SpriteAssets> {
    /// The display list, matrices and matrix stack of the frame.
    pub target: &'a mut DrawTarget<'b, M>,
    /// The sprite renderer, which draws the icons.
    pub renderer: &'a mut SpriteRenderer,
    /// The projection of the 2D draws.
    pub projection: &'a mut ViewContext,
    /// The widescreen setting.
    pub widescreen: &'a WidescreenSetting,
    /// What the sprite renderer asks of the rest of the game.
    pub environment: &'a mut E,
    /// The render-state cache.
    pub cache: &'a mut RenderStateCache,
    /// The fonts.
    pub fonts: &'a mut FontTable,
    /// The asset cache.
    pub assets: &'a mut A,
    /// The random stream of the jitter.
    pub rng: &'a mut Rng,
}

/// A glyph's entry and where its pixels lie ([`glyph_image`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphImage {
    /// The glyph's entry of the sheet.
    pub entry: GlyphEntry,
    /// The pixel format flags of the sheet.
    pub format: i32,
    /// The offset of the glyph's pixels from the sheet's start.
    pub offset: i32,
}

/// The text print state (`D_80128180` and its neighbours).
#[derive(Debug, Clone, PartialEq)]
pub struct PrintState {
    /// The queue; `None` until the first string (+0).
    pub entries: Option<Vec<PrintEntry>>,
    /// Whether the entry being drawn has a usable font (+4; the word of
    /// [`FontTable::is_loaded`]).
    pub entry_font_ready: i32,
    /// The rows of the gradient minus one (+8).
    pub gradient_rows: i32,
    /// The default colour of queued strings: red, green, blue, alpha (+0xC).
    pub default_color: Rgba8,
    /// The default background flag (+0x10).
    pub default_background: bool,
    /// The default font (+0x11).
    pub default_font: u8,
    /// The default fixed-spacing flag (+0x12).
    pub default_fixed_spacing: bool,
    /// The default jitter flag (+0x13).
    pub default_jitter: bool,
    /// The default gradient y (+0x14).
    pub default_gradient_y: i16,
    /// The default scale (+0x18).
    pub default_scale: f32,
    /// What the next byte of the string is (+0x1C).
    pub mode: ParseMode,
    /// The marker the string set (+0x1D).
    pub marker: Marker,
    /// The glyphs of the string shake (+0x1E).
    pub jitter: bool,
    /// The string's first character has been centred (+0x1F).
    pub centered: bool,
    /// The font of the string (+0x20).
    pub font: u8,
    /// Fixed spacing for the string (+0x21).
    pub fixed_spacing: bool,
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

/// The glyph `glyph_id` of `font`: its entry, the pixel format flags of the
/// sheet and the offset of the glyph's pixels from the sheet's start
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
) -> GlyphImage {
    let sheet = fonts
        .texture(font, assets)
        .expect("the font's sheet is loaded: the original reads at address 0");
    let header = FontHeader::parse(&sheet.bytes()).expect("a font sheet holds its header");
    let entry = GlyphEntry::read(&sheet, glyph_id);
    GlyphImage {
        entry,
        format: i32::from(header.format_flags()),
        offset: entry.image_offset.wrapping_add(header.data_base_offset()),
    }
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
    if let Some(colors) = palette_colors(format) {
        let palette = Address::Asset {
            asset: fonts.asset_id(font),
            offset: header.data_base_offset(),
        };
        cache.set_texture_lut(list, TextureLut::Rgba16);
        push_palette_load(list, palette, colors);
    } else {
        cache.set_texture_lut(list, TextureLut::None);
    }
}

/// The byte `at` of a queued string, read as the original reads it: the
/// terminator (0) behind the last byte.
///
/// # Panics
///
/// Behind the terminator: the original reads whatever follows the string.
fn string_byte(string: &[u8], at: usize) -> u8 {
    match at.cmp(&string.len()) {
        std::cmp::Ordering::Less => string[at],
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => {
            panic!("the string ends inside a control code: the original reads on behind it")
        }
    }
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
            default_background: false,
            default_font: 0,
            default_fixed_spacing: false,
            default_jitter: false,
            default_gradient_y: 0,
            default_scale: 0.0,
            mode: ParseMode::Text,
            marker: Marker::None,
            jitter: false,
            centered: false,
            font: 0,
            fixed_spacing: false,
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

    /// Fills the gradient strip with `count` rows ramping from 0 to 255
    /// (`func_800B5C7C`) and writes the data cache back. A count of 0 or
    /// below fills no row.
    ///
    /// # Panics
    ///
    /// For a count of 1 (the console stops on the division by zero) and for
    /// a count above 8 (the original writes past the strip).
    #[doc(alias = "func_800B5C7C")]
    pub fn fill_gradient(&mut self, environment: &mut impl PrintEnvironment, count: i32) {
        self.gradient_rows = count.wrapping_sub(1);
        for row in 0..count {
            let start = row as usize * GRADIENT_ROW_BYTES;
            let value = (row.wrapping_mul(0xFF) / self.gradient_rows) as u8;
            self.gradient[start..start + GRADIENT_ROW_BYTES].fill(value);
        }
        environment.write_back_gradient(count.wrapping_mul(GRADIENT_ROW_BYTES as i32));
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
    /// does (`func_800B5E74`).
    #[doc(alias = "func_800B5E74")]
    pub fn read_control_code(&mut self, byte: u8) -> Consumed {
        match std::mem::take(&mut self.mode) {
            ParseMode::Red => {
                self.red = byte;
                self.mode = ParseMode::Green;
            }
            ParseMode::Green => {
                self.green = byte;
                self.mode = ParseMode::Blue;
            }
            ParseMode::Blue => self.blue = byte,
            ParseMode::Alpha => self.alpha = byte,
            ParseMode::IconLow => {
                self.icon_id = i16::from(byte);
                self.mode = ParseMode::IconHigh;
            }
            ParseMode::IconHigh => {
                self.icon_id |= (u16::from(byte) << 8) as i16;
                self.mode = ParseMode::IconSize;
            }
            ParseMode::IconSize => self.icon_size = i16::from(byte),
            ParseMode::Letter => match EscapeLetter::from_byte(byte) {
                Some(EscapeLetter::JitterOff) => self.jitter = false,
                Some(EscapeLetter::JitterOn) => self.jitter = true,
                Some(EscapeLetter::SelectFont2) => {
                    self.font = ESCAPE_FONT;
                    self.marker = Marker::None;
                }
                Some(EscapeLetter::Alpha) => self.mode = ParseMode::Alpha,
                Some(EscapeLetter::Colour) => self.mode = ParseMode::Red,
                Some(EscapeLetter::Icon) => self.mode = ParseMode::IconLow,
                Some(EscapeLetter::Pause) => {}
                None => return Consumed::UnknownLetter,
            },
            ParseMode::Text => match byte {
                ESCAPE => self.mode = ParseMode::Letter,
                MARKER_LOW => self.marker = Marker::Low,
                MARKER_HIGH => self.marker = Marker::High,
                _ => return Consumed::Ordinary,
            },
        }
        Consumed::ControlCode
    }

    /// The glyph of a character (`func_800B5FE4`): outside a control code
    /// the font's glyph if there is one; a space moves the cursor by the
    /// font's width times the scale; anything else goes to the control code
    /// state machine. `None` when the character is not drawn.
    ///
    /// # Panics
    ///
    /// As [`FontTable::glyph_index`] for a font above 3.
    #[doc(alias = "func_800B5FE4")]
    pub fn next_glyph(
        &mut self,
        fonts: &FontTable,
        ch: u8,
        cursor: &mut TextCursor,
    ) -> Option<i32> {
        if self.mode == ParseMode::Text {
            let font = i32::from(self.font);
            if let Some(glyph) = fonts.glyph_index(font, i32::from(ch)) {
                return Some(i32::from(glyph));
            }
            if ch == b' ' {
                let advance = if self.fixed_spacing {
                    i32::from(fonts.default_width(font))
                } else {
                    fonts.scaled_default_width(font)
                };
                cursor.x += advance as f32 * cursor.scale;
                return None;
            }
        }
        self.read_control_code(ch);
        None
    }

    /// Resets the per-string state from the entry about to be drawn
    /// (`func_800B7174`).
    #[doc(alias = "func_800B7174")]
    pub fn start_entry(&mut self, entry: &PrintEntry) {
        self.centered = false;
        self.mode = ParseMode::Text;
        self.marker = Marker::None;
        self.font = entry.font;
        self.gradient_y = entry.gradient_y;
        self.fixed_spacing = entry.fixed_spacing;
        self.jitter = entry.jitter;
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

    /// Whether the control codes set up an icon for the next character.
    pub fn has_pending_icon(&self) -> bool {
        self.icon_id != 0 && self.icon_size != 0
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
            fixed_spacing: self.default_fixed_spacing,
            background: self.default_background,
            jitter: self.default_jitter,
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
        self.default_jitter = false;
        self.default_background = false;
        self.default_fixed_spacing = false;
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
    pub fn set_default_background(&mut self, enabled: bool) {
        self.default_background = enabled;
        if enabled {
            self.set_default_fixed_spacing(true);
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
    pub fn set_default_jitter(&mut self, enabled: bool) {
        self.default_jitter = enabled;
    }

    /// Sets the default fixed-spacing flag (`func_800B7B68`).
    #[doc(alias = "func_800B7B68")]
    pub fn set_default_fixed_spacing(&mut self, enabled: bool) {
        self.default_fixed_spacing = enabled;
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
    pub fn draw_icon<M: SpriteMatrices, E: SpriteEnvironment, A: SpriteAssets>(
        &mut self,
        draw: &mut TextDraw<'_, '_, M, E, A>,
        cursor: &mut TextCursor,
    ) {
        let scale = cursor.scale;
        let data = draw
            .assets
            .asset(i32::from(self.icon_id))
            .expect("the icon's sprite is loaded: the original reads at address 0");
        // The id is read as an unsigned halfword.
        let sprite = super::SpriteAsset::new(AssetId(u32::from(self.icon_id as u16)), data);
        let (width, height) = sprite.header().icon_size();
        let quarter_width = width / 4;
        let quarter_height = height / 4;
        if !self.centered {
            cursor.x -= quarter_width as f32 * 0.5_f32 * scale;
            self.centered = true;
        }
        let mut x = cursor.x;
        let mut y = cursor.y;
        if self.jitter {
            x += draw.rng.next_float_in(-1.0, 1.0) * scale;
            y += draw.rng.next_float_in(-1.0, 1.0) * scale;
        }
        y -= quarter_height as f32 * 0.5_f32 * scale;
        let position = [truncate_to_i32(x * 4.0_f32), truncate_to_i32(y * 4.0_f32)];
        let renderer = &mut *draw.renderer;
        renderer.set_alpha(i32::from(self.alpha));
        renderer.set_primitive_color(
            i32::from(self.red),
            i32::from(self.green),
            i32::from(self.blue),
        );
        renderer.set_size(width, height);
        renderer.set_scale(scale);
        draw.cache.set_texture_perspective(draw.target.list, true);
        renderer.draw_screen_sprite(
            draw.target,
            draw.projection,
            draw.widescreen,
            draw.environment,
            &sprite,
            i32::from(self.icon_size) - 1,
            &position,
        );
        cursor.x += quarter_width as f32 * scale;
        draw.cache.reset();
        draw.cache.set_texture_perspective(draw.target.list, false);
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
    /// As [`PrintState::draw_icon`], [`glyph_image`] and where the console
    /// stops in a conversion of a position.
    #[doc(alias = "func_800B62CC")]
    pub fn draw_character<M: SpriteMatrices, E: SpriteEnvironment, A: SpriteAssets>(
        &mut self,
        draw: &mut TextDraw<'_, '_, M, E, A>,
        ch: u8,
        cursor: &mut TextCursor,
    ) {
        let glyph_id = self.next_glyph(draw.fonts, ch, cursor);
        if self.has_pending_icon() {
            self.draw_icon(draw, cursor);
            self.entry_font_ready =
                i32::from(draw.fonts.is_loaded(i32::from(self.font), draw.assets));
            return;
        }
        let Some(glyph_id) = glyph_id else {
            return;
        };
        let scale = cursor.scale;
        let list = &mut *draw.target.list;
        draw.cache.set_prim_color(list, self.current_color());
        let font = i32::from(self.font);
        let GlyphImage {
            entry: glyph,
            format,
            offset: image_offset,
        } = glyph_image(draw.fonts, draw.assets, font, glyph_id);
        let advance = if self.fixed_spacing {
            f32::from(draw.fonts.default_width(font))
        } else {
            f32::from(glyph.width)
        };
        if !self.centered {
            cursor.x -= advance * 0.5_f32 * scale;
            self.centered = true;
        }
        let mut draw_x = cursor.x;
        let mut draw_y = cursor.y;
        if self.jitter {
            draw_x += draw.rng.next_float_in(-1.0, 1.0) * scale;
            draw_y += draw.rng.next_float_in(-1.0, 1.0) * scale;
        }
        let base_y = draw_y;
        draw_x += (advance - f32::from(glyph.width)) * 0.5_f32 * scale;
        draw_y -= f32::from(glyph.source_height) * 0.5_f32 * scale;
        let image = Address::Asset {
            asset: draw.fonts.asset_id(font),
            offset: image_offset,
        };
        if let Some(load) = GlyphLoad::of_format(format, &glyph, true) {
            load.push_commands(list, image, &glyph);
        }
        if self.gradient_y != NO_GRADIENT {
            self.load_gradient(list, i32::from(glyph.width), base_y);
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
        cursor.x += advance * scale;
        draw.cache.request_pipe_sync();
    }

    /// Draws every queued string, then empties the queue and resets the
    /// defaults (`func_800B7448`).
    ///
    /// With a non-empty queue the draw opens a block of cached drawing with
    /// the texture perspective off, and for each entry whose font is held
    /// by the asset cache ([`FontTable::is_loaded`]) it draws the background
    /// box if the entry has one, prepares the render state
    /// ([`prepare_entry`]), resets the per-string state
    /// ([`PrintState::start_entry`]) and draws the characters one by one
    /// ([`PrintState::draw_character`]). The characters run to the string's
    /// terminator and on while a marker or an unfinished control code is
    /// pending; the loop also stops as soon as the font stops being held.
    /// The block is closed ([`RenderStateCache::end`]) and the queue emptied
    /// (the vector keeps its room). The defaults are reset even if the queue
    /// is empty or was never made.
    ///
    /// `background` is the colour of the background box: the first four
    /// bytes of `D_8011A620`, ROM content (R-1.10), which the owner reads.
    ///
    /// # Panics
    ///
    /// As [`PrintState::draw_character`] and [`prepare_entry`], and if a
    /// string ends in the middle of a control code or with a marker pending:
    /// the original goes on reading the bytes behind the terminator, which
    /// the port does not have (G, latent: the game's strings are closed).
    #[doc(alias = "func_800B7448")]
    pub fn draw_queue<M: SpriteMatrices, E: SpriteEnvironment, A: SpriteAssets>(
        &mut self,
        draw: &mut TextDraw<'_, '_, M, E, A>,
        background: Rgba8,
    ) {
        let queued = self.entries.as_ref().map_or(0, Vec::len);
        if queued > 0 {
            draw.cache.begin(draw.target.list);
            draw.cache.set_texture_perspective(draw.target.list, false);
            for index in 0..queued {
                let entry = self.entries.as_ref().expect("a queue")[index].clone();
                self.entry_font_ready =
                    i32::from(draw.fonts.is_loaded(i32::from(entry.font), draw.assets));
                if self.entry_font_ready == 0 {
                    continue;
                }
                let mut cursor = TextCursor {
                    x: f32::from(entry.x),
                    y: f32::from(entry.y),
                    scale: entry.scale,
                };
                if entry.background {
                    Self::draw_background(draw, &entry, &cursor, background);
                }
                prepare_entry(
                    &entry,
                    draw.target.list,
                    draw.cache,
                    draw.fonts,
                    draw.assets,
                );
                self.start_entry(&entry);
                let mut at = 0;
                while string_byte(&entry.string, at) != 0
                    || self.marker != Marker::None
                    || self.mode != ParseMode::Text
                {
                    self.draw_character(draw, string_byte(&entry.string, at), &mut cursor);
                    if self.entry_font_ready == 0 {
                        break;
                    }
                    at += 1;
                }
            }
            draw.cache.end(draw.target.list);
            if let Some(entries) = self.entries.as_mut() {
                entries.clear();
            }
        }
        self.reset_defaults();
    }

    /// The filled box behind a string, one default glyph width of margin
    /// around the string's extent at fixed spacing (a part of
    /// `func_800B7448`). The command is the scissored fill rectangle of the
    /// decomp's `gbi.h` (`gDPScisFillRectangle`): whole pixels, none below 0.
    ///
    /// # Panics
    ///
    /// Where the console stops in the conversion of a position.
    fn draw_background<M: SpriteMatrices, E: SpriteEnvironment, A: SpriteAssets>(
        draw: &mut TextDraw<'_, '_, M, E, A>,
        entry: &PrintEntry,
        cursor: &TextCursor,
        background: Rgba8,
    ) {
        let font_width = i32::from(draw.fonts.default_width(i32::from(entry.font)));
        let half = (font_width / 2) as f32;
        let length = entry.string.len() as i32;
        let width = (length.wrapping_sub(1).wrapping_mul(font_width)) as f32;
        let list = &mut *draw.target.list;
        draw.cache.set_prim_color(list, background);
        draw.cache.set_cycle_type(list, CycleType::OneCycle);
        draw.cache.set_combiner(list, Combiner::PrimitiveOnly);
        // The macro tests each coordinate against 0 as a float and
        // converts it as an unsigned integer.
        let whole = |pixels: f32| {
            let clamped = if pixels > 0.0 { pixels } else { 0.0 };
            ScreenCoord::from_whole_pixels(truncate_to_u32(clamped) as i32)
        };
        let right = whole((cursor.x + width) + half);
        let bottom = whole((half + cursor.y) + 1.0_f32);
        let left = whole((cursor.x - half) - 1.0_f32);
        let top = whole((cursor.y - half) - 1.0_f32);
        list.push(Command::FillRectangle {
            left,
            top,
            right,
            bottom,
        });
        draw.cache.request_pipe_sync();
    }

    /// Loads the rows of the gradient strip that a glyph `columns` wide at
    /// `base_y` covers, into [`GRADIENT_TILE`] (a part of `func_800B62CC`).
    ///
    /// # Panics
    ///
    /// Where the console stops in the conversion of the strip's offset.
    fn load_gradient(&self, list: &mut DisplayList, columns: i32, base_y: f32) {
        let offset =
            truncate_to_i32((f32::from(self.gradient_y) - base_y) - self.gradient_rows as f32);
        let src_start = offset.wrapping_neg().max(0).min(self.gradient_rows);
        let dst_offset = offset.max(0);
        let line = ((columns + 8) >> 3) as u16;
        list.push(Command::SetTextureImage {
            format: ImageFormat::Intensity,
            size: PixelSize::Bits8,
            width: GRADIENT_ROW_BYTES as u16,
            image: Address::Static(StaticData::TextGradientStrip),
        });
        list.push(Command::SetTile {
            format: ImageFormat::Intensity,
            size: PixelSize::Bits8,
            line,
            memory_offset: GRADIENT_TEXTURE_MEMORY,
            tile: TileIndex::LOAD,
            palette: 0,
            t: TileWrap::CLAMP,
            s: TileWrap::CLAMP,
        });
        list.push(Command::LoadSync);
        list.push(Command::LoadTile {
            tile: TileIndex::LOAD,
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
            memory_offset: GRADIENT_TEXTURE_MEMORY,
            tile: GRADIENT_TILE,
            palette: 0,
            t: TileWrap::CLAMP,
            s: TileWrap::CLAMP,
        });
        list.push(Command::SetTileSize {
            tile: GRADIENT_TILE,
            left: TexelCoord::from_texels(0),
            top: TexelCoord::from_texels(src_start.wrapping_add(dst_offset)),
            right: TexelCoord::from_texels(columns),
            bottom: TexelCoord::from_texels(self.gradient_rows.wrapping_add(dst_offset)),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Writes(Vec<i32>);

    impl PrintEnvironment for Writes {
        fn write_back_gradient(&mut self, bytes: i32) {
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
        assert_eq!((state.default_font, state.default_jitter), (0, false));
    }

    #[test]
    fn a_background_turns_fixed_spacing_on() {
        let mut state = defaults();
        state.set_default_background(true);
        assert!(state.default_background);
        assert!(state.default_fixed_spacing);
        state.set_default_background(false);
        assert!(!state.default_background);
        assert!(state.default_fixed_spacing);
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
        state.set_default_jitter(true);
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
    fn a_string_reads_as_zero_at_its_terminator() {
        assert_eq!(string_byte(b"ab", 1), b'b');
        assert_eq!(string_byte(b"ab", 2), 0);
        assert_eq!(string_byte(b"", 0), 0);
    }

    #[test]
    #[should_panic(expected = "reads on behind it")]
    fn a_string_cannot_be_read_behind_its_terminator() {
        string_byte(b"ab", 3);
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
    fn a_gradient_of_no_rows_passes_its_negative_size_on() {
        let mut state = defaults();
        let mut writes = Writes(Vec::new());
        state.fill_gradient(&mut writes, -1);
        assert_eq!(state.gradient_rows, -2);
        assert_eq!(writes.0, [-0x20]);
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
            ESCAPE, b'c', 10, 20, 30, ESCAPE, b'a', 99, ESCAPE, b'i', 0x59, 0x0B, 4, ESCAPE, b'h',
        ];
        for byte in bytes {
            assert_eq!(state.read_control_code(byte), Consumed::ControlCode);
        }
        assert_eq!(state.current_color(), Rgba8::new(10, 20, 30, 99));
        assert_eq!((state.icon_id, state.icon_size), (0x0B59, 4));
        assert!(state.jitter);
        assert_eq!(state.mode, ParseMode::Text);
    }

    #[test]
    fn an_unknown_letter_and_an_ordinary_byte_are_told_apart() {
        let mut state = defaults();
        assert_eq!(state.read_control_code(b'x'), Consumed::Ordinary);
        assert_eq!(state.read_control_code(ESCAPE), Consumed::ControlCode);
        assert_eq!(state.read_control_code(b'x'), Consumed::UnknownLetter);
        assert_eq!(state.mode, ParseMode::Text);
        assert_eq!(state.read_control_code(MARKER_LOW), Consumed::ControlCode);
        assert_eq!(state.marker, Marker::Low);
        assert_eq!(state.read_control_code(MARKER_HIGH), Consumed::ControlCode);
        assert_eq!(state.marker, Marker::High);
        state.read_control_code(ESCAPE);
        state.read_control_code(b'j');
        assert_eq!((state.font, state.marker), (2, Marker::None));
    }

    #[test]
    fn an_entry_resets_the_string_state() {
        let mut state = defaults();
        state.mode = ParseMode::Green;
        state.icon_id = 7;
        state.icon_size = 2;
        state.centered = true;
        state.queue(0, 0, Some(b"a"));
        let entry = state.entries.clone().expect("a queue").remove(0);
        state.start_entry(&entry);
        assert_eq!(
            (state.mode, state.icon_id, state.icon_size, state.centered),
            (ParseMode::Text, 0, 0, false)
        );
        assert_eq!(state.current_color(), Rgba8::new(255, 255, 255, 255));
        assert_eq!(state.gradient_y, NO_GRADIENT);
    }
}
