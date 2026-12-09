//! `subsystems::ui::infobar::icon_row` (TUs `sc/custom_banjo.c` and `ch/honeyb.c` entry point 2): the three
//! icon-row draws and their widths.
//!
//! A row of sprite icons, one per maximum: bright for the value and dim for the rest (`draw_icon_row`), the air
//! meter drawn downwards with the remaining air bright and blue (`draw_air_meter`) and Honey B's honeycomb row,
//! which draws only the lit icons and slides the last one by a fraction (`draw_growing_row`).
//!
//! | Original | Rust |
//! |---|---|
//! | `sccustom_banjo_entrypoint_0`, `_1`, `chhoneyb_entrypoint_2` | [`draw_icon_row`], [`draw_air_meter`], [`draw_growing_row`] |
//! | `sccustom_banjo_entrypoint_2`, `_3` | [`icon_row_width`], [`air_meter_width`] |
//! | the shared fade and offsets | [`fade_in`], [`icon_offset`] |

use super::{Infobar, InfobarServices};
use bt_core::math::float::truncate_to_i32;
use bt_render::gfx::display_list::DisplayList;

/// The sprite of the icon rows' icons.
const ROW_SPRITE: i32 = 0xB4D;
/// The sprite of the air meter's icons.
const AIR_SPRITE: i32 = 0x9DA;
/// The alpha of a lit icon.
const LIT: i32 = 0xFF;
/// The alpha of a dim icon.
const DIM: i32 = 0x78;

/// The pixels the row's fade-in spans: 40 times the box's scale.
fn fade_length(scale: f32) -> i32 {
    truncate_to_i32(40.0 * scale)
}

/// The fade of the row while it slides in: 0x100 once the slide has reached the length.
#[must_use]
pub fn fade_in(slide: i32, length: i32) -> i32 {
    if slide < length {
        truncate_to_i32((1.0 - (length - slide) as f32 / length as f32) * 256.0)
    } else {
        0x100
    }
}

/// The offset of the icon `i` at the box's scale (20 pixels apart, from 40).
#[must_use]
pub fn icon_offset(i: i32, scale: f32) -> i32 {
    truncate_to_i32((i * 0x14 + 0x28) as f32 * scale)
}

/// Draws one icon: its alpha and scale, then the sprite at the position (quarter pixels).
fn draw_one<W: InfobarServices>(
    world: &mut W,
    gfx: &mut DisplayList,
    sprite: crate::actors::framework::world::AssetRef,
    alpha: i32,
    scale: f32,
    xy: [i32; 2],
) {
    world.sprite_set_alpha(alpha);
    world.sprite_set_scale(scale);
    world.sprite_draw(gfx, sprite, 0, xy);
}

/// `sccustom_banjo_entrypoint_0`: the icon row. The first `value` icons are bright, the rest dim; the mode
/// (`extra`) 1 lights only the icon of the value, 2 dims all.
#[doc(alias = "sccustom_banjo_entrypoint_0")]
pub fn draw_icon_row<W: InfobarServices>(
    world: &mut W,
    gfx: &mut DisplayList,
    bar: &Infobar,
    x: i32,
    y: i32,
) {
    let sprite = world.sprite_asset(ROW_SPRITE);
    let slide = bar.slide_offset();
    let scale = bar.scale;
    let value = bar.value;
    let count = bar.max;
    let mode = bar.extra;
    let fade = fade_in(slide, fade_length(scale));
    let mut i = count - 1;
    while i >= 0 {
        let offset = icon_offset(i, scale).min(slide);
        let alpha = match mode {
            1 => {
                if value == i + 1 {
                    LIT
                } else {
                    DIM
                }
            }
            2 => DIM,
            _ => {
                if i < value {
                    LIT
                } else {
                    DIM
                }
            }
        };
        draw_one(
            world,
            gfx,
            sprite,
            (alpha * fade) >> 8,
            scale,
            [(x + offset) * 4, y * 4],
        );
        i -= 1;
    }
}

/// `sccustom_banjo_entrypoint_1`: the air meter, drawn downwards. The icons up to the remaining air are bright
/// and tinted blue (the colour stays set for the following dim icons).
#[doc(alias = "sccustom_banjo_entrypoint_1")]
pub fn draw_air_meter<W: InfobarServices>(
    world: &mut W,
    gfx: &mut DisplayList,
    bar: &Infobar,
    x: i32,
    y: i32,
) {
    let sprite = world.sprite_asset(AIR_SPRITE);
    let slide = bar.slide_offset();
    let scale = bar.scale;
    let air = world.air_remaining();
    let count = world.air_capacity();
    let fade = fade_in(slide, fade_length(scale));
    let mut i = count - 1;
    while i >= 0 {
        let offset = icon_offset(i, scale).min(slide);
        let alpha = if i < air {
            world.sprite_set_colour(0x80, 0x80, 0xFF);
            LIT
        } else {
            DIM
        };
        draw_one(
            world,
            gfx,
            sprite,
            (alpha * fade) >> 8,
            scale,
            [x * 4, (y + offset) * 4],
        );
        i -= 1;
    }
}

/// `chhoneyb_entrypoint_2`: Honey B's honeycomb row. Only the lit icons (below the value) are drawn; the last one
/// slides in from the icon before it by the fraction in `extra`.
#[doc(alias = "chhoneyb_entrypoint_2")]
pub fn draw_growing_row<W: InfobarServices>(
    world: &mut W,
    gfx: &mut DisplayList,
    bar: &Infobar,
    x: i32,
    y: i32,
) {
    let sprite = world.sprite_asset(ROW_SPRITE);
    let slide = bar.slide_offset();
    let scale = bar.scale;
    let fraction = bar.extra_fraction();
    let value = bar.value;
    let count = bar.max;
    let fade = fade_in(slide, fade_length(scale));
    let mut i = count - 1;
    while i >= 0 {
        let mut pos = icon_offset(i, scale);
        if i < value {
            if value == i + 1 && fraction < 1.0 {
                let before = icon_offset(i - 1, scale);
                pos = truncate_to_i32(before as f32 + fraction * (pos - before) as f32);
            }
            if slide < pos {
                pos = slide;
            }
            draw_one(
                world,
                gfx,
                sprite,
                (0xFF * fade) >> 8,
                scale,
                [(x + pos) * 4, y * 4],
            );
        }
        i -= 1;
    }
}

/// `sccustom_banjo_entrypoint_2`: the width of the icon row (also the growing row's).
#[doc(alias = "sccustom_banjo_entrypoint_2")]
#[must_use]
pub fn icon_row_width(bar: &Infobar) -> i32 {
    let last = bar.max - 1;
    truncate_to_i32((last * 20 + 0x28) as f32 * bar.scale)
}

/// `sccustom_banjo_entrypoint_3`: the height of the air meter.
#[doc(alias = "sccustom_banjo_entrypoint_3")]
pub fn air_meter_width<W: InfobarServices>(world: &mut W, bar: &Infobar) -> i32 {
    let last = world.air_capacity() - 1;
    truncate_to_i32((last * 20 + 40) as f32 * bar.scale)
}
