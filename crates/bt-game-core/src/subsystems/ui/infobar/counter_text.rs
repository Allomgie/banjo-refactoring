//! `subsystems::ui::infobar::counter_text` (TUs `sc/custom.c` and `sc/custom_big.c`): the box's value as text.
//!
//! A number, "value/max", a clock or "LOTS", drawn glyph by glyph right- or left-aligned with the box's slide-in
//! offset and fade, in the small font (8 or 10 pixels between the glyphs, a tint) or the big one (16 pixels). The
//! original's static text buffers (16 bytes each; `func_800E73D4`, `func_800E6A58` and `func_800E7188` are the
//! string helpers `bt_core::util` replaces by `Vec<u8>`) are locals of the draws.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_sccustom`, `func_80800264_sccustom`, `func_808000B4_sccustom_big` | [`draw_glyphs`] with [`SMALL`], [`WIDE`], [`BIG`] |
//! | `func_808004C8_sccustom`, `func_80800000_sccustom_big` | [`number_text`] |
//! | `func_8080050C_sccustom`, `func_80800044_sccustom_big` | [`fraction_text`] (the separator is always `/`) |
//! | `func_8080084C_sccustom` | [`clock_text`] |
//! | `func_808006C4_sccustom`, `func_80800314_sccustom_big` | [`text_width`] |
//! | `sccustom_entrypoint_0` to `_7`, `sccustom_big_entrypoint_0` to `_3` | the `draw_*` and `*_width` functions |

use super::{Infobar, InfobarServices, Tint};
use bt_core::math::float::truncate_to_i32;
use bt_core::util::{append_clock_time, append_int};
use bt_render::gfx::display_list::DisplayList;

/// The size of the original's static text buffers, with the terminating zero.
const BUFFER_SIZE: usize = 16;

/// The text of a counter: the characters of one of the original's 16-byte static buffers, without the zero.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CounterText(pub Vec<u8>);

impl CounterText {
    /// The text of a buffer's characters.
    ///
    /// # Panics
    ///
    /// For 16 characters or more: the original writes past its 16-byte buffer into the next object.
    #[must_use]
    pub fn from_buffer(text: Vec<u8>) -> CounterText {
        assert!(
            text.len() < BUFFER_SIZE,
            "counter text beyond its 16-byte buffer"
        );
        CounterText(text)
    }
}

/// The glyph spacing of a text style (code constants).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlyphLayout {
    /// The pixels between two glyphs.
    pub spacing: f32,
    /// The pixels added to the first glyph's offset (on top of 24 times the box's scale).
    pub margin: f32,
    /// The least glyphs the width counts.
    pub min_glyphs: i32,
    /// Whether the text is drawn in the big font (no tint).
    pub big_font: bool,
}

/// The small font: 8 pixels between the glyphs.
pub const SMALL: GlyphLayout = GlyphLayout {
    spacing: 8.0,
    margin: 4.0,
    min_glyphs: 3,
    big_font: false,
};
/// The small font, 10 pixels between the glyphs (the fixed text).
pub const WIDE: GlyphLayout = GlyphLayout {
    spacing: 10.0,
    margin: 4.0,
    min_glyphs: 3,
    big_font: false,
};
/// The big font (asset 0xC26), 16 pixels between the glyphs.
pub const BIG: GlyphLayout = GlyphLayout {
    spacing: 16.0,
    margin: 8.0,
    min_glyphs: 2,
    big_font: true,
};

/// The big font's gradient asset.
const BIG_FONT_GRADIENT: i32 = 0xC26;
/// The value that shows the fixed text in the style `NumberOrLots`.
const LOTS_VALUE: i32 = 0x3E7;

/// `func_80800000_sccustom`, `func_80800264_sccustom`, `func_808000B4_sccustom_big`: draws a text glyph by
/// glyph, sliding in and fading with the box.
#[doc(alias = "func_80800000_sccustom")]
#[doc(alias = "func_80800264_sccustom")]
#[doc(alias = "func_808000B4_sccustom_big")]
pub fn draw_glyphs<W: InfobarServices>(
    world: &mut W,
    gfx: &mut DisplayList,
    bar: &Infobar,
    x: i32,
    y: i32,
    text: &[u8],
    layout: GlyphLayout,
) {
    let slide = bar.slide_offset();
    let scale = bar.scale;
    let align = bar.side;
    world.text_reset();
    if layout.big_font {
        world.text_set_font(1);
        world.text_set_gradient(BIG_FONT_GRADIENT);
    } else {
        match bar.tint {
            Tint::None => {}
            Tint::Grey => world.text_set_colour(0x80, 0x80, 0x80),
            Tint::Pulse => {
                let mut pulse = world.frame_counter().wrapping_shl(5) & 0x1FF;
                if pulse >= 0x100 {
                    pulse = 0x200 - pulse;
                }
                pulse = truncate_to_i32(pulse as f32 * 0.5);
                let level = (pulse + 0x7F) as u8;
                world.text_set_colour(level, level, level);
            }
        }
    }
    let slide_f = slide as f32;
    let base_x = 24.0 * scale + layout.margin;
    let alpha = if slide_f < base_x {
        truncate_to_i32((1.0 - (base_x - slide_f) / base_x) * 255.0)
    } else {
        0xFF
    };
    let last = text.len() as i32 - 1;
    world.text_set_alpha(alpha);
    world.text_begin(gfx);
    let mut i = last;
    while i >= 0 {
        let mut offset = base_x;
        offset += layout.spacing * i as f32;
        if slide_f < offset {
            offset = slide_f;
        }
        let glyph = if align == 2 {
            offset = -offset;
            text[(last - i) as usize]
        } else {
            text[i as usize]
        };
        world.text_draw_glyph(gfx, truncate_to_i32(x as f32 + offset), y, glyph);
        i -= 1;
    }
    world.text_end(gfx);
}

/// `func_808004C8_sccustom`, `func_80800000_sccustom_big`: the value as a plain number.
#[doc(alias = "func_808004C8_sccustom")]
#[doc(alias = "func_80800000_sccustom_big")]
#[must_use]
pub fn number_text(bar: &Infobar) -> CounterText {
    let mut text = Vec::new();
    append_int(&mut text, bar.value);
    CounterText::from_buffer(text)
}

/// `func_8080050C_sccustom`, `func_80800044_sccustom_big`: "value/max" (the original's separator parameter is
/// always the slash).
#[doc(alias = "func_8080050C_sccustom")]
#[doc(alias = "func_80800044_sccustom_big")]
#[must_use]
pub fn fraction_text(bar: &Infobar) -> CounterText {
    let mut text = Vec::new();
    append_int(&mut text, bar.value);
    text.push(b'/');
    append_int(&mut text, bar.max);
    CounterText::from_buffer(text)
}

/// `func_8080084C_sccustom`: the value as `h:mm:ss` (seconds).
#[doc(alias = "func_8080084C_sccustom")]
#[must_use]
pub fn clock_text(bar: &Infobar) -> CounterText {
    let mut text = Vec::new();
    append_clock_time(&mut text, bar.value);
    CounterText::from_buffer(text)
}

/// `func_808006C4_sccustom`, `func_80800314_sccustom_big`: the width of a text, counted as at least the layout's
/// glyphs.
#[doc(alias = "func_808006C4_sccustom")]
#[doc(alias = "func_80800314_sccustom_big")]
#[must_use]
pub fn text_width(bar: &Infobar, text: &[u8], layout: GlyphLayout) -> i32 {
    let mut len = text.len() as i32;
    let scale = bar.scale;
    if len < layout.min_glyphs {
        len = layout.min_glyphs;
    }
    len -= 1;
    truncate_to_i32(24.0 * scale + layout.margin + layout.spacing * len as f32)
}

/// `sccustom_entrypoint_0`: draws the value as a number.
#[doc(alias = "sccustom_entrypoint_0")]
pub fn draw_number<W: InfobarServices>(
    world: &mut W,
    gfx: &mut DisplayList,
    bar: &Infobar,
    x: i32,
    y: i32,
) {
    let text = number_text(bar);
    draw_glyphs(world, gfx, bar, x, y, &text.0, SMALL);
}

/// `sccustom_entrypoint_1`: draws the value as a number, the fixed text for 999.
#[doc(alias = "sccustom_entrypoint_1")]
pub fn draw_number_or_lots<W: InfobarServices>(
    world: &mut W,
    gfx: &mut DisplayList,
    bar: &Infobar,
    x: i32,
    y: i32,
) {
    if bar.value == LOTS_VALUE {
        let tables = world.infobar_tables();
        draw_glyphs(world, gfx, bar, x, y, &tables.lots_text, WIDE);
        return;
    }
    let text = number_text(bar);
    draw_glyphs(world, gfx, bar, x, y, &text.0, SMALL);
}

/// `sccustom_entrypoint_2`: draws "value/max"; the tint turns grey when they are equal.
#[doc(alias = "sccustom_entrypoint_2")]
pub fn draw_fraction<W: InfobarServices>(
    world: &mut W,
    gfx: &mut DisplayList,
    bar: &mut Infobar,
    x: i32,
    y: i32,
) {
    if bar.max == bar.value {
        bar.set_tint(Tint::Grey);
    }
    let text = fraction_text(bar);
    draw_glyphs(world, gfx, bar, x, y, &text.0, SMALL);
}

/// `sccustom_entrypoint_6`: draws the value as a clock.
#[doc(alias = "sccustom_entrypoint_6")]
pub fn draw_clock<W: InfobarServices>(
    world: &mut W,
    gfx: &mut DisplayList,
    bar: &Infobar,
    x: i32,
    y: i32,
) {
    let text = clock_text(bar);
    draw_glyphs(world, gfx, bar, x, y, &text.0, SMALL);
}

/// `sccustom_big_entrypoint_0`: draws the value as a number in the big font.
#[doc(alias = "sccustom_big_entrypoint_0")]
pub fn draw_big_number<W: InfobarServices>(
    world: &mut W,
    gfx: &mut DisplayList,
    bar: &Infobar,
    x: i32,
    y: i32,
) {
    let text = number_text(bar);
    draw_glyphs(world, gfx, bar, x, y, &text.0, BIG);
}

/// `sccustom_big_entrypoint_1`: draws "value/max" in the big font.
#[doc(alias = "sccustom_big_entrypoint_1")]
pub fn draw_big_fraction<W: InfobarServices>(
    world: &mut W,
    gfx: &mut DisplayList,
    bar: &Infobar,
    x: i32,
    y: i32,
) {
    let text = fraction_text(bar);
    draw_glyphs(world, gfx, bar, x, y, &text.0, BIG);
}

/// `sccustom_entrypoint_3`: the width of the number.
#[doc(alias = "sccustom_entrypoint_3")]
pub fn number_width<W: InfobarServices>(_world: &mut W, bar: &Infobar) -> i32 {
    text_width(bar, &number_text(bar).0, SMALL)
}

/// `sccustom_entrypoint_4`: the width of the number, of the fixed text for 999.
#[doc(alias = "sccustom_entrypoint_4")]
pub fn number_or_lots_width<W: InfobarServices>(world: &mut W, bar: &Infobar) -> i32 {
    if bar.value == LOTS_VALUE {
        let tables = world.infobar_tables();
        return text_width(bar, &tables.lots_text, WIDE);
    }
    text_width(bar, &number_text(bar).0, SMALL)
}

/// `sccustom_entrypoint_5`: the width of "value/max".
#[doc(alias = "sccustom_entrypoint_5")]
pub fn fraction_width<W: InfobarServices>(_world: &mut W, bar: &Infobar) -> i32 {
    text_width(bar, &fraction_text(bar).0, SMALL)
}

/// `sccustom_entrypoint_7`: the width of the clock.
#[doc(alias = "sccustom_entrypoint_7")]
pub fn clock_width<W: InfobarServices>(_world: &mut W, bar: &Infobar) -> i32 {
    text_width(bar, &clock_text(bar).0, SMALL)
}

/// `sccustom_big_entrypoint_2`: the width of the number in the big font.
#[doc(alias = "sccustom_big_entrypoint_2")]
pub fn big_number_width<W: InfobarServices>(_world: &mut W, bar: &Infobar) -> i32 {
    text_width(bar, &number_text(bar).0, BIG)
}

/// `sccustom_big_entrypoint_3`: the width of "value/max" in the big font.
#[doc(alias = "sccustom_big_entrypoint_3")]
pub fn big_fraction_width<W: InfobarServices>(_world: &mut W, bar: &Infobar) -> i32 {
    text_width(bar, &fraction_text(bar).0, BIG)
}
