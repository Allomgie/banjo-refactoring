//! `subsystems::dialog::zoombox::draw`: the box's draw (`gczoombox_entrypoint_2` and its four helpers,
//! plan `plans/4d/l3/zoombox.md` F29 to F32): the text with the arrow's blink, the box, the portrait or two
//! crossfading ones, the mouth's step and the alpha's fade.
//!
//! # Panics (glitch candidates)
//!
//! An icon code beside the table's nine entries cannot happen (the codes are 0x7F to 0x87); a line without
//! its terminator within its 48 bytes: "zoombox: line without terminator" (the original reads on); a line
//! whose icons expand beside the draw line's 48 bytes: [`EXPANDED`] (the original writes into the next draw
//! line).

use bt_core::math::float::truncate_to_i32;
use bt_render::gfx::display_list::DisplayList;

use super::frame::{ZoomboxWorld, animate_mouth};
use super::record::{LINE_BYTES, TextLine, Zoombox, ZoomboxFlags, ZoomboxState, is_icon_code};
use crate::subsystems::dialog::Portrait;

/// The panic of a line that expands beside its 48 bytes (the original writes into the next draw line).
pub const EXPANDED: &str = "zoombox: expanded line beside the draw line's 48 bytes";

/// The portrait that has no picture (the box shows its text only).
const NO_PICTURE: Portrait = Portrait(0x44);

/// The draw calls of the zoombox (D-27): `_fxdialog_entrypoint_0` to `_4` (the display list is the added
/// parameter, Q-4dL3-11), the text printer and `_fxfontstring_entrypoint_3`.
pub trait ZoomboxDrawWorld {
    /// `_fxdialog_entrypoint_0`: the placement reset.
    fn reset_dialog_picture_placement(&mut self);
    /// `_fxdialog_entrypoint_1`: the picture's origin.
    fn set_dialog_picture_origin(&mut self, x: i32, y: i32);
    /// `_fxdialog_entrypoint_2`: the picture's scale.
    fn set_dialog_picture_scale(&mut self, scale: f32);
    /// `_fxdialog_entrypoint_3`: the box's model.
    fn draw_dialog_model(&mut self, gfx: &mut DisplayList, width: f32, mirror: i32, alpha: i32);
    /// `_fxdialog_entrypoint_4`: a portrait's sprite frame.
    #[allow(clippy::too_many_arguments)]
    fn draw_dialog_sprite(
        &mut self,
        gfx: &mut DisplayList,
        portrait: i32,
        frame: i32,
        dx: f32,
        dy: f32,
        alpha: i32,
        mirror: i32,
    );
    /// `func_800B7A98`: the printer's defaults.
    fn printer_reset(&mut self);
    /// `func_800B7B8C`: the printer's colour.
    fn printer_color(&mut self, r: i32, g: i32, b: i32);
    /// `func_800B7ADC`: the printer's alpha.
    fn printer_alpha(&mut self, alpha: i32);
    /// `func_800B7B38`: the printer's font.
    fn printer_font(&mut self, font: i32);
    /// `func_800B7B2C`: the printer's clip line.
    fn printer_clip(&mut self, clip: i32);
    /// `func_800B798C`: a line queued at a place; `slot` is the record's draw line (0: +0x060, 1: +0x090),
    /// whose bytes the printer reads.
    fn print_line(&mut self, x: i32, y: i32, slot: usize, line: &TextLine);
    /// `_fxfontstring_entrypoint_3`: appends an icon's code to a line (after its terminator).
    fn append_icon(&mut self, line: &mut TextLine, sprite: i16, size: i32);
}

/// `func_80800E44_gczoombox`: the line `index` of the box copied into its draw line, each icon code (0x7F to
/// 0x87) expanded by the font string's code of the icon sprite, in the size of the arrow's blink phase.
///
/// # Panics
///
/// "zoombox: line without terminator".
#[doc(alias = "func_80800E44_gczoombox")]
pub(super) fn expand_icons<W: ZoomboxWorld + ZoomboxDrawWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
    index: usize,
) {
    let size = truncate_to_i32(zoombox.blink);
    let source = zoombox.lines[index];
    let mut out = 0_usize;
    zoombox.draw_lines[index][0] = 0;
    let mut cursor = 0_usize;
    loop {
        let byte = *source
            .get(cursor)
            .expect("zoombox: line without terminator");
        if byte == 0 {
            break;
        }
        if is_icon_code(byte) {
            assert!(out < LINE_BYTES, "{EXPANDED}");
            zoombox.draw_lines[index][out] = 0;
            let sprite = world.zoombox_tables().icon_sprites[usize::from(0x87 - byte)];
            world.append_icon(&mut zoombox.draw_lines[index], sprite, size);
            out = 0;
            while out < LINE_BYTES && zoombox.draw_lines[index][out] != 0 {
                out += 1;
            }
        } else {
            assert!(out < LINE_BYTES, "{EXPANDED}");
            zoombox.draw_lines[index][out] = byte;
            out += 1;
        }
        cursor += 1;
    }
    assert!(out < LINE_BYTES, "{EXPANDED}");
    zoombox.draw_lines[index][out] = 0;
}

/// The colour of the text, each channel scaled by the box's alpha.
fn text_color(zoombox: &Zoombox) -> (i32, i32, i32) {
    let alpha = f32::from(zoombox.box_alpha) / 255.0;
    let scaled = |channel: u8| truncate_to_i32(f32::from(channel) * alpha);
    (
        scaled(zoombox.color.r),
        scaled(zoombox.color.g),
        scaled(zoombox.color.b),
    )
}

/// `func_80800FE0_gczoombox`: the two text lines and the arrow's blink.
#[doc(alias = "func_80800FE0_gczoombox")]
fn draw_text<W: ZoomboxWorld + ZoomboxDrawWorld>(world: &mut W, zoombox: &mut Zoombox) {
    let (r, g, b) = text_color(zoombox);
    world.printer_reset();
    world.printer_color(r, g, b);
    world.printer_alpha(i32::from(zoombox.alpha));
    let flags = zoombox.flags;
    if flags.contains(ZoomboxFlags::MEDIUM_FONT) {
        world.printer_font(1);
    } else if flags.contains(ZoomboxFlags::LARGE_FONT) {
        world.printer_font(2);
    }
    let x = f32::from(zoombox.x);
    let scale = zoombox.scale;
    let text_x = if zoombox.portrait == NO_PICTURE {
        truncate_to_i32(x + 4.0 * scale)
    } else if flags.contains(ZoomboxFlags::RIGHT_SIDE) {
        if world.game_mode() == 4 {
            truncate_to_i32(x - zoombox.open_extent * (216.0 * scale))
        } else {
            truncate_to_i32((0x130 - i32::from(zoombox.x)) as f32 + 8.0 * scale)
        }
    } else if flags.contains(ZoomboxFlags::MEDIUM_FONT) {
        truncate_to_i32(x + (24.0 * scale + 8.0))
    } else {
        truncate_to_i32(x + (24.0 * scale + 4.0))
    };
    if flags.contains(ZoomboxFlags::FIRST_LINE_SHOWN) {
        if flags.contains(ZoomboxFlags::SCROLLING) {
            let height = if flags.contains(ZoomboxFlags::LARGE_FONT) {
                15
            } else {
                12
            };
            world.printer_clip(i32::from(zoombox.y) - height / 2);
        }
        expand_icons(world, zoombox, 0);
        world.print_line(
            text_x,
            truncate_to_i32(zoombox.line_tops[0]),
            0,
            &zoombox.draw_lines[0],
        );
    }
    if flags.contains(ZoomboxFlags::SECOND_LINE_SHOWN) {
        world.printer_clip(-0x7FFF);
        expand_icons(world, zoombox, 1);
        world.print_line(
            text_x,
            truncate_to_i32(zoombox.line_tops[1]),
            1,
            &zoombox.draw_lines[1],
        );
    }
    let rising = flags.contains(ZoomboxFlags::BLINK_RISING);
    let step = if rising { 1.0 } else { -1.0 };
    let delta = if flags.contains(ZoomboxFlags::INTRO_TIME) {
        world.intro_frame_delta()
    } else {
        world.frame_delta()
    };
    zoombox.blink += delta * 10.0 * step;
    if 4.0 <= zoombox.blink {
        zoombox.blink = 3.999;
        zoombox.flags.set(ZoomboxFlags::BLINK_RISING, !rising);
    } else if zoombox.blink < 0.0 {
        zoombox.flags.set(ZoomboxFlags::BLINK_RISING, !rising);
        zoombox.blink = 0.0;
    }
}

/// The picture's mirror flag: the right-hand box is mirrored.
fn mirror(zoombox: &Zoombox) -> i32 {
    i32::from(zoombox.flags.contains(ZoomboxFlags::RIGHT_SIDE))
}

/// `func_80801424_gczoombox`: the box's model.
#[doc(alias = "func_80801424_gczoombox")]
fn draw_box<W: ZoomboxDrawWorld>(world: &mut W, zoombox: &Zoombox, gfx: &mut DisplayList) {
    world.reset_dialog_picture_placement();
    world.set_dialog_picture_origin(i32::from(zoombox.x), i32::from(zoombox.y));
    world.set_dialog_picture_scale(zoombox.scale);
    world.draw_dialog_model(
        gfx,
        216.0 * zoombox.scale * zoombox.open,
        mirror(zoombox) * 2,
        i32::from(zoombox.alpha),
    );
}

/// `func_808014A8_gczoombox`: a portrait's sprite at its offsets, by `alpha` (1.0 alone, the crossfade's
/// share with two).
#[doc(alias = "func_808014A8_gczoombox")]
fn draw_portrait<W: ZoomboxDrawWorld>(
    world: &mut W,
    zoombox: &Zoombox,
    gfx: &mut DisplayList,
    offset: [i8; 2],
    asset: u16,
    alpha: f32,
) {
    if zoombox.portrait == NO_PICTURE {
        return;
    }
    let scale = zoombox.scale;
    let shown = i32::from(zoombox.alpha) * i32::from(zoombox.box_alpha);
    world.draw_dialog_sprite(
        gfx,
        i32::from(asset),
        i32::from(zoombox.mouth_frame),
        f32::from(offset[0]) * scale,
        f32::from(offset[1]) * scale,
        truncate_to_i32(shown as f32 * alpha / 255.0),
        mirror(zoombox),
    );
}

/// `gczoombox_entrypoint_2`: draws a shown box (visible and not idle): its text, the box, the mouth's step,
/// the portrait or the two, and the fade of its alpha toward its target.
#[doc(alias = "gczoombox_entrypoint_2")]
pub fn draw_zoombox<W: ZoomboxWorld + ZoomboxDrawWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
    gfx: &mut DisplayList,
) {
    if !zoombox.flags.contains(ZoomboxFlags::VISIBLE) || zoombox.state == ZoomboxState::Idle {
        return;
    }
    let target = if zoombox.flags.contains(ZoomboxFlags::BRIGHT_DIM) {
        0xAA
    } else {
        0x80
    };
    draw_text(world, zoombox);
    draw_box(world, zoombox, gfx);
    if zoombox.voice_mode == super::VoiceMode::SILENT
        || (world.frame_sub_mode() == 0 && !world.progress_flag(0x650))
    {
        animate_mouth(world, zoombox, false);
    } else {
        let talking = zoombox.flags.contains(ZoomboxFlags::TALKING);
        animate_mouth(world, zoombox, talking);
    }
    if zoombox.flags.contains(ZoomboxFlags::TWO_PORTRAITS) {
        draw_portrait(
            world,
            zoombox,
            gfx,
            zoombox.portrait_offset,
            zoombox.portrait_asset,
            1.0 - zoombox.crossfade,
        );
        draw_portrait(
            world,
            zoombox,
            gfx,
            zoombox.previous_portrait_offset,
            zoombox.previous_portrait_asset,
            zoombox.crossfade,
        );
    } else {
        draw_portrait(
            world,
            zoombox,
            gfx,
            zoombox.portrait_offset,
            zoombox.portrait_asset,
            1.0,
        );
    }
    let limit = if zoombox.flags.contains(ZoomboxFlags::TRANSLUCENT) {
        0xAA
    } else {
        0xFF
    };
    let lit = zoombox.flags.contains(ZoomboxFlags::LIT);
    let mut alpha = i32::from(zoombox.box_alpha);
    if !lit && target < alpha {
        alpha = (alpha - 0x10).max(target);
    }
    if lit && alpha < limit {
        alpha = (alpha + 0x10).min(limit);
    }
    if alpha == 0xFF && zoombox.flags.contains(ZoomboxFlags::TRANSLUCENT) {
        alpha = 0xAA;
    }
    zoombox.box_alpha = alpha as i16;
}
