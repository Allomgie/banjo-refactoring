//! The encoding of the typed commands into the two words of an F3DEX2
//! command, as the macros of libultra's `gbi.h` build them.
//!
//! This is the only code of the port that knows the bit layout of `gbi.h`
//! (the game is built with `F3DEX_GBI_2`). It exists for the comparison
//! with the original: the oracle tests encode the port's list and compare
//! it command by command with the words the original wrote. The game
//! itself never encodes; the platform's backend reads the typed commands.
//!
//! A command is two 32-bit words. The first holds the opcode in its top
//! byte and parameters below it; the second holds parameters or an
//! address. An address is not a number in the port, so [`encode`] returns
//! the second word as an [`Operand`]: data, or the [`Address`] the word
//! stands for, which the comparison turns into what the original's pointer
//! refers to.
//!
//! One function per command or family, in the order of [`Command`]. The
//! opcode numbers and field layouts are the public interface of the
//! microcode (`gbi.h`), not decompiled code.

use bt_core::math::color::Rgba8;

use super::address::{Address, Segment};
use super::combine::{
    AlphaCombine, AlphaFactor, AlphaTerm, ColorA, ColorB, ColorC, ColorCombine, ColorD, CombineMode,
};
use super::display_list::Command;
use super::matrix::FixedPointMatrix;
use super::modes::{
    AlphaCompare, Blend, BlendAlpha, BlendColor, BlendWeight, ColorDither, CoverageMode, CycleType,
    DepthMode, DepthPixel, FillColor, GeometryMode, ImageFormat, LookAtAxis, MatrixOperation,
    MatrixTarget, PipelineMode, PixelSize, RenderMode, Rgba5551, ScissorMode, ScreenCoord,
    TexelCoord, TextureFilter, TextureLod, TextureLut, TileIndex, TileWrap,
};
use super::viewport::RspViewport;

/// The second word of an encoded command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    /// Parameters.
    Data(u32),
    /// The address of what the command points to.
    Address(Address),
}

/// An encoded command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Encoded {
    /// The first word: the opcode in the top byte, parameters below.
    pub w0: u32,
    /// The second word.
    pub w1: Operand,
}

impl Encoded {
    const fn data(w0: u32, w1: u32) -> Encoded {
        Encoded {
            w0,
            w1: Operand::Data(w1),
        }
    }

    const fn address(w0: u32, address: Address) -> Encoded {
        Encoded {
            w0,
            w1: Operand::Address(address),
        }
    }
}

// The opcodes (`gbi.h`, the F3DEX2 block and the RDP commands).
const G_VTX: u32 = 0x01;
const G_TRI2: u32 = 0x06;
const G_TEXTURE: u32 = 0xD7;
const G_POPMTX: u32 = 0xD8;
const G_GEOMETRYMODE: u32 = 0xD9;
const G_MTX: u32 = 0xDA;
const G_MOVEWORD: u32 = 0xDB;
const G_MOVEMEM: u32 = 0xDC;
const G_DL: u32 = 0xDE;
const G_ENDDL: u32 = 0xDF;
const G_RDPHALF_1: u32 = 0xE1;
const G_SETOTHERMODE_L: u32 = 0xE2;
const G_SETOTHERMODE_H: u32 = 0xE3;
const G_TEXRECT: u32 = 0xE4;
const G_RDPLOADSYNC: u32 = 0xE6;
const G_RDPPIPESYNC: u32 = 0xE7;
const G_RDPTILESYNC: u32 = 0xE8;
const G_RDPFULLSYNC: u32 = 0xE9;
const G_SETSCISSOR: u32 = 0xED;
const G_LOADTLUT: u32 = 0xF0;
const G_RDPHALF_2: u32 = 0xF1;
const G_SETTILESIZE: u32 = 0xF2;
const G_LOADBLOCK: u32 = 0xF3;
const G_LOADTILE: u32 = 0xF4;
const G_SETTILE: u32 = 0xF5;
const G_FILLRECT: u32 = 0xF6;
const G_SETFILLCOLOR: u32 = 0xF7;
const G_SETFOGCOLOR: u32 = 0xF8;
const G_SETBLENDCOLOR: u32 = 0xF9;
const G_SETPRIMCOLOR: u32 = 0xFA;
const G_SETENVCOLOR: u32 = 0xFB;
const G_SETCOMBINE: u32 = 0xFC;
const G_SETTIMG: u32 = 0xFD;
const G_SETZIMG: u32 = 0xFE;
const G_SETCIMG: u32 = 0xFF;

/// `G_DL_PUSH`: the list is called, not branched to.
const G_DL_PUSH: u32 = 0;
/// `G_MW_SEGMENT`: the index of the segment table for `G_MOVEWORD`.
const G_MW_SEGMENT: u32 = 0x06;
/// `G_MV_VIEWPORT`: the index of the viewport for `G_MOVEMEM`.
const G_MV_VIEWPORT: u32 = 8;
/// `G_MV_LIGHT`: the index of the lights for `G_MOVEMEM` (F3DEX2).
const G_MV_LIGHT: u32 = 10;
/// `G_MVO_LOOKATX`, `G_MVO_LOOKATY`: the offsets of the look-at's two
/// lights in the RSP's light block.
const G_MVO_LOOKATX: u32 = 0;
const G_MVO_LOOKATY: u32 = 24;
/// `sizeof(Light)`: the bytes of a light (libultra's `Light_t`).
const LIGHT_BYTES: u32 = 16;
/// `sizeof(Vp)`: the bytes of a viewport.
const VIEWPORT_BYTES: u32 = 16;
/// `G_MW_PERSPNORM`: the index of the perspective normalisation for
/// `G_MOVEWORD`.
const G_MW_PERSPNORM: u32 = 0x0E;
/// `G_MW_FOG`: the index of the fog factor for `G_MOVEWORD`.
const G_MW_FOG: u32 = 0x08;

// The parameter bits of a matrix command (`G_MTX_*`, the F3DEX2 values).
/// `G_MTX_PUSH`: the stack's top is pushed first (`G_MTX_NOPUSH` is 0).
const G_MTX_PUSH: u32 = 0x01;
/// `G_MTX_LOAD`: the matrix replaces the top (`G_MTX_MUL` is 0).
const G_MTX_LOAD: u32 = 0x02;
/// `G_MTX_PROJECTION`: the projection matrix (`G_MTX_MODELVIEW` is 0).
const G_MTX_PROJECTION: u32 = 0x04;
/// `sizeof(Mtx)`: a fixed-point matrix is 16 words.
const MTX_SIZE: u32 = 64;

// The fields of the other-mode words (`G_MDSFT_*`): the shift of each
// field in its word, and its width in bits.
const G_MDSFT_ALPHACOMPARE: u32 = 0;
const ALPHACOMPARE_BITS: u32 = 2;
const G_MDSFT_RGBDITHER: u32 = 6;
const RGBDITHER_BITS: u32 = 2;
const G_MDSFT_RENDERMODE: u32 = 3;
const RENDERMODE_BITS: u32 = 29;
const G_MDSFT_TEXTFILT: u32 = 12;
const TEXTFILT_BITS: u32 = 2;
const G_MDSFT_TEXTLUT: u32 = 14;
const TEXTLUT_BITS: u32 = 2;
const G_MDSFT_TEXTLOD: u32 = 16;
const TEXTLOD_BITS: u32 = 1;
const G_MDSFT_TEXTPERSP: u32 = 19;
const TEXTPERSP_BITS: u32 = 1;
const G_MDSFT_CYCLETYPE: u32 = 20;
const CYCLETYPE_BITS: u32 = 2;
const G_MDSFT_PIPELINE: u32 = 23;
const PIPELINE_BITS: u32 = 1;

/// `_SHIFTL(value, shift, width)` of `gbi.h`: the low `width` bits of
/// `value`, moved up by `shift`.
const fn field(value: u32, shift: u32, width: u32) -> u32 {
    (value & ((1 << width) - 1)) << shift
}

/// The opcode in the top byte of the first word.
const fn opcode(op: u32) -> u32 {
    field(op, 24, 8)
}

/// The two words of the first command of the microcode that `command`
/// stands for: the only one of every command but a texture rectangle,
/// whose texture coordinates are the two that follow ([`encode`]).
fn encode_one(command: &Command) -> Encoded {
    match *command {
        Command::PipeSync => no_parameter(G_RDPPIPESYNC),
        Command::FullSync => no_parameter(G_RDPFULLSYNC),
        Command::EndList => no_parameter(G_ENDDL),
        Command::CallList(list) => call_list(list),
        Command::SetSegment { segment, base } => set_segment(segment, base),
        Command::GeometryMode { clear, set } => geometry_mode(clear, set),
        Command::SetCombine(mode) => set_combine(mode),
        Command::SetCycleType(cycle_type) => other_mode_high(
            G_MDSFT_CYCLETYPE,
            CYCLETYPE_BITS,
            cycle_type_code(cycle_type),
        ),
        Command::SetTextureFilter(filter) => {
            other_mode_high(G_MDSFT_TEXTFILT, TEXTFILT_BITS, texture_filter_code(filter))
        }
        Command::SetTextureLut(lut) => {
            other_mode_high(G_MDSFT_TEXTLUT, TEXTLUT_BITS, texture_lut_code(lut))
        }
        Command::SetTexturePerspective(on) => {
            other_mode_high(G_MDSFT_TEXTPERSP, TEXTPERSP_BITS, u32::from(on))
        }
        Command::SetRenderMode(mode) => set_render_mode(mode),
        Command::SetPrimColor {
            min_level,
            lod_fraction,
            color,
        } => set_prim_color(min_level, lod_fraction, color),
        Command::SetScissor {
            mode,
            left,
            top,
            right,
            bottom,
        } => set_scissor(mode, left, top, right, bottom),
        Command::SetFillColor(color) => set_fill_color(color),
        Command::FillRectangle {
            left,
            top,
            right,
            bottom,
        } => fill_rectangle(left, top, right, bottom),
        Command::SetColorImage {
            format,
            size,
            width,
            image,
        } => set_image(G_SETCIMG, format, size, u32::from(width), image),
        // `gDPSetDepthImage`: `gSetImage` with format 0, size 0 and width 1.
        Command::SetDepthImage(image) => {
            set_image(G_SETZIMG, ImageFormat::Rgba, PixelSize::Bits4, 1, image)
        }
        Command::SetViewport(viewport) => set_viewport(viewport),
        Command::SetTextureImage {
            format,
            size,
            width,
            image,
        } => set_image(G_SETTIMG, format, size, u32::from(width), image),
        Command::SetTile {
            format,
            size,
            line,
            memory_offset,
            tile,
            palette,
            t,
            s,
        } => set_tile(format, size, line, memory_offset, tile, palette, t, s),
        Command::LoadSync => no_parameter(G_RDPLOADSYNC),
        Command::LoadTile {
            tile,
            left,
            top,
            right,
            bottom,
        } => tile_rectangle(G_LOADTILE, tile, left, top, right, bottom),
        Command::SetTileSize {
            tile,
            left,
            top,
            right,
            bottom,
        } => tile_rectangle(G_SETTILESIZE, tile, left, top, right, bottom),
        Command::TextureRectangle {
            tile,
            left,
            top,
            right,
            bottom,
            ..
        } => texture_rectangle(tile, left, top, right, bottom),
        Command::Matrix {
            matrix,
            target,
            operation,
            push,
        } => load_matrix(matrix, target, operation, push),
        Command::PerspectiveNormalize(scale) => perspective_normalize(scale),
        Command::PopMatrix { count } => pop_matrix(count),
        Command::TileSync => no_parameter(G_RDPTILESYNC),
        Command::LoadBlock {
            tile,
            left,
            top,
            last_texel,
            dxt,
        } => load_block(tile, left, top, last_texel, dxt),
        Command::LoadTlut { tile, count } => load_tlut(tile, count),
        Command::SetEnvColor(color) => set_color(G_SETENVCOLOR, color),
        Command::SetBlendColor(color) => set_color(G_SETBLENDCOLOR, color),
        Command::SetFogColor(color) => set_color(G_SETFOGCOLOR, color),
        Command::SetFogFactor { multiplier, offset } => fog_factor(multiplier, offset),
        Command::SetAlphaCompare(mode) => other_mode(
            G_SETOTHERMODE_L,
            G_MDSFT_ALPHACOMPARE,
            ALPHACOMPARE_BITS,
            alpha_compare_code(mode),
        ),
        Command::SetColorDither(mode) => {
            other_mode_high(G_MDSFT_RGBDITHER, RGBDITHER_BITS, color_dither_code(mode))
        }
        Command::SetPipelineMode(mode) => {
            other_mode_high(G_MDSFT_PIPELINE, PIPELINE_BITS, pipeline_mode_code(mode))
        }
        Command::SetLookAt { axis, light } => set_look_at(axis, light),
        Command::Texture {
            scale_s,
            scale_t,
            level,
            tile,
            on,
        } => texture(scale_s, scale_t, level, tile, on),
        Command::SetTextureLod(lod) => {
            other_mode_high(G_MDSFT_TEXTLOD, TEXTLOD_BITS, texture_lod_code(lod))
        }
        Command::LoadVertices {
            vertices,
            count,
            first,
        } => load_vertices(vertices, count, first),
        Command::Triangles2 { first, second } => triangles2(first, second),
    }
}

/// Every command of the microcode that `command` stands for, in order:
/// one, or three for a texture rectangle ([`Command::slots`]).
pub fn encode(command: &Command) -> impl Iterator<Item = Encoded> {
    let halves = match *command {
        Command::TextureRectangle {
            s, t, ds_dx, dt_dy, ..
        } => Some([
            texture_rectangle_half(G_RDPHALF_1, s, t),
            texture_rectangle_half(G_RDPHALF_2, ds_dx, dt_dy),
        ]),
        _ => None,
    };
    std::iter::once(encode_one(command)).chain(halves.into_iter().flatten())
}

/// `gDPNoParam` and `gSPEndDisplayList`: the opcode, and a zero word.
const fn no_parameter(op: u32) -> Encoded {
    Encoded::data(opcode(op), 0)
}

/// `gSPDisplayList`: `gDma1p(G_DL, list, 0, G_DL_PUSH)`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_DL` |
/// | 0 | 16–23 | `G_DL_PUSH` (0): call |
/// | 0 | 0–15 | length, 0 |
/// | 1 | | the list |
const fn call_list(list: Address) -> Encoded {
    Encoded::address(opcode(G_DL) | field(G_DL_PUSH, 16, 8), list)
}

/// `gSPSegment`: `gMoveWd(G_MW_SEGMENT, segment * 4, base)`, which F3DEX2
/// writes with `gDma1p`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_MOVEWORD` |
/// | 0 | 16–23 | `G_MW_SEGMENT` |
/// | 0 | 0–15 | the offset in the segment table: four times the segment |
/// | 1 | | the base |
const fn set_segment(segment: Segment, base: Address) -> Encoded {
    Encoded::address(
        opcode(G_MOVEWORD) | field(G_MW_SEGMENT, 16, 8) | field(segment.number() as u32 * 4, 0, 16),
        base,
    )
}

/// `gSPGeometryMode(clear, set)`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_GEOMETRYMODE` |
/// | 0 | 0–23 | the flags to keep: the complement of `clear` |
/// | 1 | | the flags to set, the whole word |
const fn geometry_mode(clear: GeometryMode, set: GeometryMode) -> Encoded {
    Encoded::data(
        opcode(G_GEOMETRYMODE) | field(!clear.bits(), 0, 24),
        set.bits(),
    )
}

/// `gDPSetCombineLERP`. Each cycle computes `(a - b) * c + d` for colour
/// and alpha.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_SETCOMBINE` |
/// | 0 | 20–23 | colour `a` of cycle 1 |
/// | 0 | 15–19 | colour `c` of cycle 1 |
/// | 0 | 12–14 | alpha `a` of cycle 1 |
/// | 0 | 9–11 | alpha `c` of cycle 1 |
/// | 0 | 5–8 | colour `a` of cycle 2 |
/// | 0 | 0–4 | colour `c` of cycle 2 |
/// | 1 | 28–31 | colour `b` of cycle 1 |
/// | 1 | 24–27 | colour `b` of cycle 2 |
/// | 1 | 21–23 | alpha `a` of cycle 2 |
/// | 1 | 18–20 | alpha `c` of cycle 2 |
/// | 1 | 15–17 | colour `d` of cycle 1 |
/// | 1 | 12–14 | alpha `b` of cycle 1 |
/// | 1 | 9–11 | alpha `d` of cycle 1 |
/// | 1 | 6–8 | colour `d` of cycle 2 |
/// | 1 | 3–5 | alpha `b` of cycle 2 |
/// | 1 | 0–2 | alpha `d` of cycle 2 |
const fn set_combine(mode: CombineMode) -> Encoded {
    let ColorCombine {
        a: a0,
        b: b0,
        c: c0,
        d: d0,
    } = mode.first.color;
    let AlphaCombine {
        a: alpha_a0,
        b: alpha_b0,
        c: alpha_c0,
        d: alpha_d0,
    } = mode.first.alpha;
    let ColorCombine {
        a: a1,
        b: b1,
        c: c1,
        d: d1,
    } = mode.second.color;
    let AlphaCombine {
        a: alpha_a1,
        b: alpha_b1,
        c: alpha_c1,
        d: alpha_d1,
    } = mode.second.alpha;
    Encoded::data(
        opcode(G_SETCOMBINE)
            | field(color_a_code(a0), 20, 4)
            | field(color_c_code(c0), 15, 5)
            | field(alpha_term_code(alpha_a0), 12, 3)
            | field(alpha_factor_code(alpha_c0), 9, 3)
            | field(color_a_code(a1), 5, 4)
            | field(color_c_code(c1), 0, 5),
        field(color_b_code(b0), 28, 4)
            | field(color_b_code(b1), 24, 4)
            | field(alpha_term_code(alpha_a1), 21, 3)
            | field(alpha_factor_code(alpha_c1), 18, 3)
            | field(color_d_code(d0), 15, 3)
            | field(alpha_term_code(alpha_b0), 12, 3)
            | field(alpha_term_code(alpha_d0), 9, 3)
            | field(color_d_code(d1), 6, 3)
            | field(alpha_term_code(alpha_b1), 3, 3)
            | field(alpha_term_code(alpha_d1), 0, 3),
    )
}

/// `G_CCMUX_*` for place `a`. `gbi.h` gives the constant 0 the number 31,
/// of which the four bits of the field keep 15.
const fn color_a_code(input: ColorA) -> u32 {
    match input {
        ColorA::Combined => 0,
        ColorA::Texel0 => 1,
        ColorA::Texel1 => 2,
        ColorA::Primitive => 3,
        ColorA::Shade => 4,
        ColorA::Environment => 5,
        ColorA::One => 6,
        ColorA::Noise => 7,
        ColorA::Zero => 15,
    }
}

/// `G_CCMUX_*` for place `b`; the constant 0 is 15, as in place `a`.
const fn color_b_code(input: ColorB) -> u32 {
    match input {
        ColorB::Combined => 0,
        ColorB::Texel0 => 1,
        ColorB::Texel1 => 2,
        ColorB::Primitive => 3,
        ColorB::Shade => 4,
        ColorB::Environment => 5,
        ColorB::KeyCenter => 6,
        ColorB::ConvertK4 => 7,
        ColorB::Zero => 15,
    }
}

/// `G_CCMUX_*` for place `c`, whose field has five bits.
const fn color_c_code(input: ColorC) -> u32 {
    match input {
        ColorC::Combined => 0,
        ColorC::Texel0 => 1,
        ColorC::Texel1 => 2,
        ColorC::Primitive => 3,
        ColorC::Shade => 4,
        ColorC::Environment => 5,
        ColorC::KeyScale => 6,
        ColorC::CombinedAlpha => 7,
        ColorC::Texel0Alpha => 8,
        ColorC::Texel1Alpha => 9,
        ColorC::PrimitiveAlpha => 10,
        ColorC::ShadeAlpha => 11,
        ColorC::EnvironmentAlpha => 12,
        ColorC::LodFraction => 13,
        ColorC::PrimitiveLodFraction => 14,
        ColorC::ConvertK5 => 15,
        ColorC::Zero => 31,
    }
}

/// `G_CCMUX_*` for place `d`; of the 31 of the constant 0 the three bits of
/// the field keep 7.
const fn color_d_code(input: ColorD) -> u32 {
    match input {
        ColorD::Combined => 0,
        ColorD::Texel0 => 1,
        ColorD::Texel1 => 2,
        ColorD::Primitive => 3,
        ColorD::Shade => 4,
        ColorD::Environment => 5,
        ColorD::One => 6,
        ColorD::Zero => 7,
    }
}

/// `G_ACMUX_*` for the places `a`, `b` and `d`.
const fn alpha_term_code(input: AlphaTerm) -> u32 {
    match input {
        AlphaTerm::Combined => 0,
        AlphaTerm::Texel0 => 1,
        AlphaTerm::Texel1 => 2,
        AlphaTerm::Primitive => 3,
        AlphaTerm::Shade => 4,
        AlphaTerm::Environment => 5,
        AlphaTerm::One => 6,
        AlphaTerm::Zero => 7,
    }
}

/// `G_ACMUX_*` for place `c`.
const fn alpha_factor_code(input: AlphaFactor) -> u32 {
    match input {
        AlphaFactor::LodFraction => 0,
        AlphaFactor::Texel0 => 1,
        AlphaFactor::Texel1 => 2,
        AlphaFactor::Primitive => 3,
        AlphaFactor::Shade => 4,
        AlphaFactor::Environment => 5,
        AlphaFactor::PrimitiveLodFraction => 6,
        AlphaFactor::Zero => 7,
    }
}

/// `gSPSetOtherMode(cmd, shift, width, data)` of F3DEX2, the family of the
/// commands that set one field of the RDP's other-mode words.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_SETOTHERMODE_H` or `G_SETOTHERMODE_L` |
/// | 0 | 8–15 | `32 - shift - width` |
/// | 0 | 0–7 | `width - 1` |
/// | 1 | | the field's value at its place in the other-mode word |
const fn other_mode(op: u32, shift: u32, width: u32, word: u32) -> Encoded {
    Encoded::data(
        opcode(op) | field(32 - shift - width, 8, 8) | field(width - 1, 0, 8),
        word,
    )
}

/// A field of the high other-mode word (`gDPSetCycleType`,
/// `gDPSetTextureFilter`, `gDPSetTextureLUT`, `gDPSetTexturePersp`):
/// `code` is the field's value before the shift to its place.
const fn other_mode_high(shift: u32, width: u32, code: u32) -> Encoded {
    other_mode(G_SETOTHERMODE_H, shift, width, code << shift)
}

/// `G_CYC_*`, before the shift to its field.
const fn cycle_type_code(cycle_type: CycleType) -> u32 {
    match cycle_type {
        CycleType::OneCycle => 0,
        CycleType::TwoCycle => 1,
        CycleType::Copy => 2,
        CycleType::Fill => 3,
    }
}

/// `G_TF_*`, before the shift to its field.
const fn texture_filter_code(filter: TextureFilter) -> u32 {
    match filter {
        TextureFilter::Point => 0,
        TextureFilter::Bilerp => 2,
        TextureFilter::Average => 3,
    }
}

/// `G_TT_*`, before the shift to its field.
const fn texture_lut_code(lut: TextureLut) -> u32 {
    match lut {
        TextureLut::None => 0,
        TextureLut::Rgba16 => 2,
        TextureLut::Ia16 => 3,
    }
}

/// `G_AC_*`, before the shift to its field.
const fn alpha_compare_code(mode: AlphaCompare) -> u32 {
    match mode {
        AlphaCompare::None => 0,
        AlphaCompare::Threshold => 1,
        AlphaCompare::Dither => 3,
    }
}

/// `G_CD_*`, before the shift to its field.
const fn color_dither_code(mode: ColorDither) -> u32 {
    match mode {
        ColorDither::MagicSquare => 0,
        ColorDither::Bayer => 1,
        ColorDither::Noise => 2,
        ColorDither::Disabled => 3,
    }
}

/// `G_PM_*`, before the shift to its field.
const fn pipeline_mode_code(mode: PipelineMode) -> u32 {
    match mode {
        PipelineMode::ManyPrimitives => 0,
        PipelineMode::OnePrimitive => 1,
    }
}

/// `gDPSetRenderMode(c0, c1)`: the 29 bits of the low other-mode word from
/// bit 3 up, the two arguments of the macro joined.
///
/// The field at its place in the word (the value of the second word):
///
/// | Bits | Field |
/// |---|---|
/// | 30–31, 26–27, 22–23, 18–19 | the blender of cycle 1: first colour, its factor, second colour, its factor |
/// | 28–29, 24–25, 20–21, 16–17 | the same of cycle 2 |
/// | 14 | `FORCE_BL` |
/// | 13 | `ALPHA_CVG_SEL` |
/// | 12 | `CVG_X_ALPHA` |
/// | 10–11 | `ZMODE_*` |
/// | 8–9 | `CVG_DST_*` |
/// | 7 | `CLR_ON_CVG` |
/// | 6 | `IM_RD` |
/// | 5 | `Z_UPD` |
/// | 4 | `Z_CMP` |
/// | 3 | `AA_EN` |
const fn set_render_mode(mode: RenderMode) -> Encoded {
    let word = blend_bits(mode.first_cycle, 30)
        | blend_bits(mode.second_cycle, 28)
        | field(mode.force_blend as u32, 14, 1)
        | field(mode.alpha_from_coverage as u32, 13, 1)
        | field(mode.coverage_times_alpha as u32, 12, 1)
        | field(depth_mode_code(mode.depth_mode), 10, 2)
        | field(coverage_mode_code(mode.coverage), 8, 2)
        | field(mode.color_on_coverage as u32, 7, 1)
        | field(mode.image_read as u32, 6, 1)
        | field(mode.depth_update as u32, 5, 1)
        | field(mode.depth_compare as u32, 4, 1)
        | field(mode.antialias as u32, 3, 1);
    other_mode(G_SETOTHERMODE_L, G_MDSFT_RENDERMODE, RENDERMODE_BITS, word)
}

/// `GBL_c1` (`top` 30) and `GBL_c2` (`top` 28): the four inputs of one
/// cycle's blender, four bits apart, from the first colour at `top` down.
const fn blend_bits(blend: Blend, top: u32) -> u32 {
    field(blend_color_code(blend.first), top, 2)
        | field(blend_alpha_code(blend.first_factor), top - 4, 2)
        | field(blend_color_code(blend.second), top - 8, 2)
        | field(blend_weight_code(blend.second_factor), top - 12, 2)
}

/// `G_BL_CLR_*`.
const fn blend_color_code(color: BlendColor) -> u32 {
    match color {
        BlendColor::Input => 0,
        BlendColor::Memory => 1,
        BlendColor::Blend => 2,
        BlendColor::Fog => 3,
    }
}

/// `G_BL_A_IN`, `G_BL_A_FOG`, `G_BL_A_SHADE`, `G_BL_0`.
const fn blend_alpha_code(alpha: BlendAlpha) -> u32 {
    match alpha {
        BlendAlpha::Input => 0,
        BlendAlpha::Fog => 1,
        BlendAlpha::Shade => 2,
        BlendAlpha::Zero => 3,
    }
}

/// `G_BL_1MA`, `G_BL_A_MEM`, `G_BL_1`, `G_BL_0`.
const fn blend_weight_code(weight: BlendWeight) -> u32 {
    match weight {
        BlendWeight::OneMinusAlpha => 0,
        BlendWeight::Memory => 1,
        BlendWeight::One => 2,
        BlendWeight::Zero => 3,
    }
}

/// `ZMODE_*`, before the shift to its field.
const fn depth_mode_code(mode: DepthMode) -> u32 {
    match mode {
        DepthMode::Opaque => 0,
        DepthMode::Interpenetrating => 1,
        DepthMode::Translucent => 2,
        DepthMode::Decal => 3,
    }
}

/// `CVG_DST_*`, before the shift to its field.
const fn coverage_mode_code(mode: CoverageMode) -> u32 {
    match mode {
        CoverageMode::Clamp => 0,
        CoverageMode::Wrap => 1,
        CoverageMode::Full => 2,
        CoverageMode::Save => 3,
    }
}

/// `gDPSetPrimColor(m, l, r, g, b, a)`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_SETPRIMCOLOR` |
/// | 0 | 8–15 | the minimum level of detail |
/// | 0 | 0–7 | the level-of-detail fraction |
/// | 1 | 24–31, 16–23, 8–15, 0–7 | red, green, blue, alpha |
const fn set_prim_color(min_level: u8, lod_fraction: u8, color: Rgba8) -> Encoded {
    Encoded::data(
        opcode(G_SETPRIMCOLOR) | field(min_level as u32, 8, 8) | field(lod_fraction as u32, 0, 8),
        rgba_word(color),
    )
}

/// `gDPSetScissor(mode, ulx, uly, lrx, lry)`, with the coordinates in
/// quarter pixels.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_SETSCISSOR` |
/// | 0 | 12–23 | left |
/// | 0 | 0–11 | top |
/// | 1 | 24–25 | `G_SC_*` |
/// | 1 | 12–23 | right |
/// | 1 | 0–11 | bottom |
const fn set_scissor(
    mode: ScissorMode,
    left: ScreenCoord,
    top: ScreenCoord,
    right: ScreenCoord,
    bottom: ScreenCoord,
) -> Encoded {
    Encoded::data(
        opcode(G_SETSCISSOR)
            | field(left.quarters() as u32, 12, 12)
            | field(top.quarters() as u32, 0, 12),
        field(scissor_mode_code(mode), 24, 2)
            | field(right.quarters() as u32, 12, 12)
            | field(bottom.quarters() as u32, 0, 12),
    )
}

/// `G_SC_*`.
const fn scissor_mode_code(mode: ScissorMode) -> u32 {
    match mode {
        ScissorMode::NonInterlace => 0,
        ScissorMode::EvenInterlace => 2,
        ScissorMode::OddInterlace => 3,
    }
}

/// `gDPSetFillColor`: `gDPSetColor(G_SETFILLCOLOR, word)`. The word is two
/// 16-bit pixels, both the same here.
const fn set_fill_color(color: FillColor) -> Encoded {
    let pixel = match color {
        FillColor::Color(pixel) => rgba5551_bits(pixel),
        FillColor::Depth(pixel) => depth_pixel_bits(pixel),
    };
    Encoded::data(opcode(G_SETFILLCOLOR), (pixel << 16) | pixel)
}

/// `GPACK_RGBA5551`: red in bits 11–15, green in 6–10, blue in 1–5, alpha
/// in bit 0.
const fn rgba5551_bits(pixel: Rgba5551) -> u32 {
    field(pixel.red() as u32, 11, 5)
        | field(pixel.green() as u32, 6, 5)
        | field(pixel.blue() as u32, 1, 5)
        | field(pixel.opaque as u32, 0, 1)
}

/// `GPACK_ZDZ`: the depth in bits 2–15, the slope in bits 0–1.
const fn depth_pixel_bits(pixel: DepthPixel) -> u32 {
    field(pixel.depth() as u32, 2, 14) | field(pixel.slope() as u32, 0, 2)
}

/// `gDPFillRectangle(ulx, uly, lrx, lry)`. The macro takes whole pixels
/// and writes them from bit 2 of each 12-bit field up; the fields are the
/// RDP's coordinates in quarter pixels.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_FILLRECT` |
/// | 0 | 12–23 | right |
/// | 0 | 0–11 | bottom |
/// | 1 | 12–23 | left |
/// | 1 | 0–11 | top |
const fn fill_rectangle(
    left: ScreenCoord,
    top: ScreenCoord,
    right: ScreenCoord,
    bottom: ScreenCoord,
) -> Encoded {
    Encoded::data(
        opcode(G_FILLRECT)
            | field(right.quarters() as u32, 12, 12)
            | field(bottom.quarters() as u32, 0, 12),
        field(left.quarters() as u32, 12, 12) | field(top.quarters() as u32, 0, 12),
    )
}

/// `gSetImage(cmd, fmt, siz, width, image)`, the family of
/// `gDPSetColorImage`, `gDPSetDepthImage` and `gDPSetTextureImage`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_SETCIMG`, `G_SETZIMG` or `G_SETTIMG` |
/// | 0 | 21–23 | `G_IM_FMT_*` |
/// | 0 | 19–20 | `G_IM_SIZ_*` |
/// | 0 | 0–11 | the width minus one |
/// | 1 | | the image |
const fn set_image(
    op: u32,
    format: ImageFormat,
    size: PixelSize,
    width: u32,
    image: Address,
) -> Encoded {
    Encoded::address(
        opcode(op)
            | field(image_format_code(format), 21, 3)
            | field(pixel_size_code(size), 19, 2)
            | field(width.wrapping_sub(1), 0, 12),
        image,
    )
}

/// `G_IM_FMT_*`.
const fn image_format_code(format: ImageFormat) -> u32 {
    match format {
        ImageFormat::Rgba => 0,
        ImageFormat::Yuv => 1,
        ImageFormat::ColorIndex => 2,
        ImageFormat::IntensityAlpha => 3,
        ImageFormat::Intensity => 4,
    }
}

/// `G_IM_SIZ_*`.
const fn pixel_size_code(size: PixelSize) -> u32 {
    match size {
        PixelSize::Bits4 => 0,
        PixelSize::Bits8 => 1,
        PixelSize::Bits16 => 2,
        PixelSize::Bits32 => 3,
    }
}

/// `gSPViewport`: `gDma2p(G_MOVEMEM, viewport, sizeof(Vp), G_MV_VIEWPORT, 0)`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_MOVEMEM` |
/// | 0 | 19–23 | the length: the bytes minus one, in units of 8 |
/// | 0 | 8–15 | the offset in units of 8, 0 |
/// | 0 | 0–7 | `G_MV_VIEWPORT` |
/// | 1 | | the viewport |
const fn set_viewport(viewport: Address) -> Encoded {
    Encoded::address(
        opcode(G_MOVEMEM)
            | field((VIEWPORT_BYTES - 1) / 8, 19, 5)
            | field(0, 8, 8)
            | field(G_MV_VIEWPORT, 0, 8),
        viewport,
    )
}

/// `gDPSetTile`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_SETTILE` |
/// | 0 | 21–23 | `G_IM_FMT_*` |
/// | 0 | 19–20 | `G_IM_SIZ_*` |
/// | 0 | 9–17 | the line length in 64-bit words |
/// | 0 | 0–8 | the offset in texture memory in 64-bit words |
/// | 1 | 24–26 | the tile |
/// | 1 | 20–23 | the palette |
/// | 1 | 18–19 | t: `G_TX_MIRROR`, `G_TX_CLAMP` |
/// | 1 | 14–17 | t: the mask |
/// | 1 | 10–13 | t: the shift |
/// | 1 | 8–9 | s: `G_TX_MIRROR`, `G_TX_CLAMP` |
/// | 1 | 4–7 | s: the mask |
/// | 1 | 0–3 | s: the shift |
#[allow(clippy::too_many_arguments)]
const fn set_tile(
    format: ImageFormat,
    size: PixelSize,
    line: u16,
    memory_offset: u16,
    tile: TileIndex,
    palette: u8,
    t: TileWrap,
    s: TileWrap,
) -> Encoded {
    Encoded::data(
        opcode(G_SETTILE)
            | field(image_format_code(format), 21, 3)
            | field(pixel_size_code(size), 19, 2)
            | field(line as u32, 9, 9)
            | field(memory_offset as u32, 0, 9),
        field(tile.number() as u32, 24, 3)
            | field(palette as u32, 20, 4)
            | field(tile_wrap_code(t), 18, 2)
            | field(t.mask as u32, 14, 4)
            | field(t.shift as u32, 10, 4)
            | field(tile_wrap_code(s), 8, 2)
            | field(s.mask as u32, 4, 4)
            | field(s.shift as u32, 0, 4),
    )
}

/// `G_TX_MIRROR` (1) and `G_TX_CLAMP` (2); `G_TX_NOMIRROR` and `G_TX_WRAP`
/// are 0.
const fn tile_wrap_code(wrap: TileWrap) -> u32 {
    (wrap.mirror as u32) | ((wrap.clamp as u32) << 1)
}

/// `gDPLoadTileGeneric(cmd, tile, uls, ult, lrs, lrt)`, the family of
/// `gDPLoadTile` and `gDPSetTileSize`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_LOADTILE` or `G_SETTILESIZE` |
/// | 0 | 12–23 | the left edge |
/// | 0 | 0–11 | the top edge |
/// | 1 | 24–26 | the tile |
/// | 1 | 12–23 | the right edge |
/// | 1 | 0–11 | the bottom edge |
const fn tile_rectangle(
    op: u32,
    tile: TileIndex,
    left: TexelCoord,
    top: TexelCoord,
    right: TexelCoord,
    bottom: TexelCoord,
) -> Encoded {
    Encoded::data(
        opcode(op) | field(left.quarters() as u32, 12, 12) | field(top.quarters() as u32, 0, 12),
        field(tile.number() as u32, 24, 3)
            | field(right.quarters() as u32, 12, 12)
            | field(bottom.quarters() as u32, 0, 12),
    )
}

/// The first command of `gSPTextureRectangle`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_TEXRECT` |
/// | 0 | 12–23 | the right edge |
/// | 0 | 0–11 | the bottom edge |
/// | 1 | 24–26 | the tile |
/// | 1 | 12–23 | the left edge |
/// | 1 | 0–11 | the top edge |
const fn texture_rectangle(
    tile: TileIndex,
    left: ScreenCoord,
    top: ScreenCoord,
    right: ScreenCoord,
    bottom: ScreenCoord,
) -> Encoded {
    Encoded::data(
        opcode(G_TEXRECT)
            | field(right.quarters() as u32, 12, 12)
            | field(bottom.quarters() as u32, 0, 12),
        field(tile.number() as u32, 24, 3)
            | field(left.quarters() as u32, 12, 12)
            | field(top.quarters() as u32, 0, 12),
    )
}

/// The second and third command of `gSPTextureRectangle`:
/// `gImmp1(G_RDPHALF_1, s, t)` and `gImmp1(G_RDPHALF_2, dsdx, dtdy)`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_RDPHALF_1` or `G_RDPHALF_2` |
/// | 1 | 16–31 | s, or its step |
/// | 1 | 0–15 | t, or its step |
const fn texture_rectangle_half(op: u32, first: i16, second: i16) -> Encoded {
    Encoded::data(
        opcode(op),
        field(first as u32, 16, 16) | field(second as u32, 0, 16),
    )
}

/// `gSPMatrix(matrix, parameters)`: F3DEX2 writes it with
/// `gDma2p(G_MTX, matrix, sizeof(Mtx), parameters ^ G_MTX_PUSH, 0)`. The
/// microcode's push bit is the inverse of the macro's: the macro flips it.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_MTX` |
/// | 0 | 19–23 | the size in 8-byte units minus one: `(sizeof(Mtx) - 1) / 8` |
/// | 0 | 8–15 | the offset in 8-byte units, 0 |
/// | 0 | 0–7 | the parameters with the push bit flipped: bit 0 set for "no push", bit 1 `G_MTX_LOAD`, bit 2 `G_MTX_PROJECTION` |
/// | 1 | | the matrix |
const fn load_matrix(
    matrix: Address,
    target: MatrixTarget,
    operation: MatrixOperation,
    push: bool,
) -> Encoded {
    let parameters = matrix_target_code(target)
        | matrix_operation_code(operation)
        | if push { G_MTX_PUSH } else { 0 };
    Encoded::address(
        opcode(G_MTX)
            | field((MTX_SIZE - 1) / 8, 19, 5)
            | field(0, 8, 8)
            | field(parameters ^ G_MTX_PUSH, 0, 8),
        matrix,
    )
}

const fn matrix_target_code(target: MatrixTarget) -> u32 {
    match target {
        MatrixTarget::ModelView => 0,
        MatrixTarget::Projection => G_MTX_PROJECTION,
    }
}

const fn matrix_operation_code(operation: MatrixOperation) -> u32 {
    match operation {
        MatrixOperation::Multiply => 0,
        MatrixOperation::Load => G_MTX_LOAD,
    }
}

/// `gSPPerspNormalize(scale)`: `gMoveWd(G_MW_PERSPNORM, 0, scale)`, which
/// F3DEX2 writes with `gDma1p`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_MOVEWORD` |
/// | 0 | 16–23 | `G_MW_PERSPNORM` |
/// | 0 | 0–15 | the offset, 0 |
/// | 1 | | the factor |
const fn perspective_normalize(scale: u16) -> Encoded {
    Encoded::data(
        opcode(G_MOVEWORD) | field(G_MW_PERSPNORM, 16, 8) | field(0, 0, 16),
        scale as u32,
    )
}

/// `gSPPopMatrixN(n, num)`: `gDma2p(G_POPMTX, num * 64, 64, 2, 0)`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_POPMTX` |
/// | 0 | 19–23 | the size in 8-byte units minus one: `(sizeof(Mtx) - 1) / 8` |
/// | 0 | 8–15 | the offset, 0 |
/// | 0 | 0–7 | 2 |
/// | 1 | | `num * sizeof(Mtx)`: the bytes to pop |
const fn pop_matrix(count: u8) -> Encoded {
    Encoded::data(
        opcode(G_POPMTX) | field((MTX_SIZE - 1) / 8, 19, 5) | field(0, 8, 8) | field(2, 0, 8),
        count as u32 * MTX_SIZE,
    )
}

/// `gDPLoadBlock(tile, uls, ult, lrs, dxt)`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_LOADBLOCK` |
/// | 0 | 12–23 | the first texel's column |
/// | 0 | 0–11 | the first texel's row |
/// | 1 | 24–26 | the tile |
/// | 1 | 12–23 | the last texel |
/// | 1 | 0–11 | `dxt` |
const fn load_block(tile: TileIndex, left: u16, top: u16, last_texel: u16, dxt: u16) -> Encoded {
    Encoded::data(
        opcode(G_LOADBLOCK) | field(left as u32, 12, 12) | field(top as u32, 0, 12),
        field(tile.number() as u32, 24, 3)
            | field(last_texel as u32, 12, 12)
            | field(dxt as u32, 0, 12),
    )
}

/// `gDPLoadTLUTCmd(tile, count)`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_LOADTLUT` |
/// | 1 | 24–26 | the tile |
/// | 1 | 14–23 | the number of colours minus one |
const fn load_tlut(tile: TileIndex, count: u16) -> Encoded {
    Encoded::data(
        opcode(G_LOADTLUT),
        field(tile.number() as u32, 24, 3) | field(count as u32, 14, 10),
    )
}

/// `gDPSetEnvColor`, `gDPSetBlendColor` and `gDPSetFogColor`:
/// `gDPSetColor(cmd, packed)`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_SETENVCOLOR`, `G_SETBLENDCOLOR` or `G_SETFOGCOLOR` |
/// | 1 | 24–31, 16–23, 8–15, 0–7 | red, green, blue, alpha |
const fn set_color(op: u32, color: Rgba8) -> Encoded {
    Encoded::data(opcode(op), rgba_word(color))
}

/// A colour as the second word of the colour commands: red, green, blue
/// and alpha from the top byte down.
const fn rgba_word(color: Rgba8) -> u32 {
    field(color.r as u32, 24, 8)
        | field(color.g as u32, 16, 8)
        | field(color.b as u32, 8, 8)
        | field(color.a as u32, 0, 8)
}

/// `gSPFogFactor(fm, fo)`: `gMoveWd(G_MW_FOG, G_MWO_FOG, packed)`, which
/// F3DEX2 writes with `gDma1p`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_MOVEWORD` |
/// | 0 | 16–23 | `G_MW_FOG` |
/// | 0 | 0–15 | the offset in the table, `G_MWO_FOG`, 0 |
/// | 1 | 16–31 | the multiplier |
/// | 1 | 0–15 | the offset |
const fn fog_factor(multiplier: i16, offset: i16) -> Encoded {
    Encoded::data(
        opcode(G_MOVEWORD) | field(G_MW_FOG, 16, 8) | field(0, 0, 16),
        field(multiplier as u32, 16, 16) | field(offset as u32, 0, 16),
    )
}

/// `gSPLookAtX` and `gSPLookAtY` (F3DEX2): `gDma2p(G_MOVEMEM, light,
/// sizeof(Light), G_MV_LIGHT, G_MVO_LOOKATX or G_MVO_LOOKATY)`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_MOVEMEM` |
/// | 0 | 19–23 | `(sizeof(Light) - 1) / 8`: 1 |
/// | 0 | 8–15 | the offset in the light block divided by 8: 0 (x) or 3 (y) |
/// | 0 | 0–7 | `G_MV_LIGHT` |
/// | 1 | | the light |
const fn set_look_at(axis: LookAtAxis, light: Address) -> Encoded {
    let offset = match axis {
        LookAtAxis::X => G_MVO_LOOKATX,
        LookAtAxis::Y => G_MVO_LOOKATY,
    };
    Encoded::address(
        opcode(G_MOVEMEM)
            | field((LIGHT_BYTES - 1) / 8, 19, 5)
            | field(offset / 8, 8, 8)
            | field(G_MV_LIGHT, 0, 8),
        light,
    )
}

/// `gSPTexture(s, t, level, tile, on)`; F3DEX2 has a zero byte (`BOWTIE_VAL`)
/// in bits 16 to 23.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_TEXTURE` |
/// | 0 | 11–13 | `level` |
/// | 0 | 8–10 | `tile` |
/// | 0 | 1–7 | `on` |
/// | 1 | 16–31 | `s` |
/// | 1 | 0–15 | `t` |
const fn texture(scale_s: u16, scale_t: u16, level: u8, tile: TileIndex, on: bool) -> Encoded {
    Encoded::data(
        opcode(G_TEXTURE)
            | field(0, 16, 8)
            | field(level as u32, 11, 3)
            | field(tile.number() as u32, 8, 3)
            | field(on as u32, 1, 7),
        field(scale_s as u32, 16, 16) | field(scale_t as u32, 0, 16),
    )
}

/// `G_TL_*`, before the shift to its field.
const fn texture_lod_code(lod: TextureLod) -> u32 {
    match lod {
        TextureLod::Tile => 0,
        TextureLod::LevelOfDetail => 1,
    }
}

/// `gSPVertex(v, n, v0)`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_VTX` |
/// | 0 | 12–19 | `n` |
/// | 0 | 1–7 | `v0 + n` |
/// | 1 | | the vertices |
const fn load_vertices(vertices: Address, count: u8, first: u8) -> Encoded {
    Encoded::address(
        opcode(G_VTX)
            | field(count as u32, 12, 8)
            | field((first as u32).wrapping_add(count as u32), 1, 7),
        vertices,
    )
}

/// One triangle's corners as `__gsSP1Triangle_w1` packs them: the indices
/// times two, one per byte.
const fn triangle_bytes(corners: [u8; 3]) -> u32 {
    field(corners[0] as u32 * 2, 16, 8)
        | field(corners[1] as u32 * 2, 8, 8)
        | field(corners[2] as u32 * 2, 0, 8)
}

/// `gSP2Triangles(v00, v01, v02, 0, v10, v11, v12, 0)`.
///
/// | Word | Bits | Field |
/// |---|---|---|
/// | 0 | 24–31 | `G_TRI2` |
/// | 0 | 16–23, 8–15, 0–7 | the corners of the first triangle, times 2 |
/// | 1 | 16–23, 8–15, 0–7 | the corners of the second triangle, times 2 |
const fn triangles2(first: [u8; 3], second: [u8; 3]) -> Encoded {
    Encoded::data(
        opcode(G_TRI2) | triangle_bytes(first),
        triangle_bytes(second),
    )
}

/// The 16 words of libultra's `Mtx`, as the RSP reads a matrix: first the
/// integer parts of the 16 elements, row by row, two to a word, then their
/// fractions in the same order.
pub fn matrix_words(matrix: &FixedPointMatrix) -> [u32; 16] {
    let mut words = [0; 16];
    for (pair, elements) in matrix.elements.as_flattened().chunks_exact(2).enumerate() {
        let (first, second) = (elements[0] as u32, elements[1] as u32);
        words[pair] = (first & 0xFFFF_0000) | (second >> 16);
        words[pair + 8] = (first << 16) | (second & 0xFFFF);
    }
    words
}

/// The eight halfwords of libultra's `Vp`: the scale, then the
/// translation, each padded to four.
pub const fn viewport_halfwords(viewport: &RspViewport) -> [i16; 8] {
    let (s, t) = (viewport.scale, viewport.translate);
    [s[0], s[1], s[2], s[3], t[0], t[1], t[2], t[3]]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::address::{AssetId, FrameBuffer, ImageHandle, SegmentAddress, StaticData};
    use crate::gfx::combine::CombineCycle;
    use crate::gfx::viewport::ViewportSlot;

    fn words(command: Command) -> (u32, u32) {
        match encode_one(&command) {
            Encoded {
                w0,
                w1: Operand::Data(w1),
            } => (w0, w1),
            other => panic!("{command:?} has an address: {other:?}"),
        }
    }

    fn with_address(command: Command) -> (u32, Address) {
        match encode_one(&command) {
            Encoded {
                w0,
                w1: Operand::Address(address),
            } => (w0, address),
            other => panic!("{command:?} has no address: {other:?}"),
        }
    }

    #[test]
    fn commands_without_parameters_are_their_opcode() {
        assert_eq!(words(Command::PipeSync), (0xE700_0000, 0));
        assert_eq!(words(Command::FullSync), (0xE900_0000, 0));
        assert_eq!(words(Command::EndList), (0xDF00_0000, 0));
    }

    #[test]
    fn a_matrix_command_has_its_size_and_flipped_push_bit() {
        let matrix = Address::Frame {
            buffer: FrameBuffer::Matrices,
            offset: 0x80,
        };
        let command = |target, operation, push| {
            with_address(Command::Matrix {
                matrix,
                target,
                operation,
                push,
            })
        };
        use MatrixOperation::{Load, Multiply};
        use MatrixTarget::{ModelView, Projection};
        // gSPMatrix(m, G_MTX_MODELVIEW | G_MTX_MUL | G_MTX_NOPUSH): the size
        // field (63 / 8 = 7 at bit 19) and the flipped push bit.
        assert_eq!(command(ModelView, Multiply, false), (0xDA38_0001, matrix));
        // Each parameter alone.
        assert_eq!(command(ModelView, Multiply, true), (0xDA38_0000, matrix));
        assert_eq!(command(ModelView, Load, false), (0xDA38_0003, matrix));
        assert_eq!(command(Projection, Multiply, false), (0xDA38_0005, matrix));
        // All of them.
        assert_eq!(command(Projection, Load, false), (0xDA38_0007, matrix));
        assert_eq!(command(Projection, Load, true), (0xDA38_0006, matrix));
    }

    #[test]
    fn the_perspective_normalisation_is_a_word_of_the_move_word_command() {
        assert_eq!(words(Command::PerspectiveNormalize(0)), (0xDB0E_0000, 0));
        assert_eq!(words(Command::PerspectiveNormalize(1)), (0xDB0E_0000, 1));
        assert_eq!(
            words(Command::PerspectiveNormalize(0xFFFF)),
            (0xDB0E_0000, 0xFFFF)
        );
    }

    #[test]
    fn a_list_call_carries_its_address() {
        for address in [
            Address::Static(StaticData::FrameSetup),
            Address::Segmented(SegmentAddress::start_of(Segment::FACE_CULLING)),
            Address::Image(ImageHandle(7)),
            Address::Frame {
                buffer: FrameBuffer::DisplayList,
                offset: 0x40,
            },
            Address::Asset {
                asset: AssetId(0x9F4),
                offset: 0x88,
            },
            Address::Static(StaticData::WeatherParticleSetup),
            Address::Static(StaticData::WeatherParticleModes),
        ] {
            assert_eq!(
                with_address(Command::CallList(address)),
                (0xDE00_0000, address)
            );
        }
    }

    #[test]
    fn a_segment_base_is_a_word_of_the_segment_table() {
        let base = Address::Static(StaticData::BackFaceCulling);
        let at = |number| {
            with_address(Command::SetSegment {
                segment: Segment::new(number),
                base,
            })
        };
        assert_eq!(at(0), (0xDB06_0000, base));
        assert_eq!(at(7), (0xDB06_001C, base));
        assert_eq!(at(15), (0xDB06_003C, base));
    }

    #[test]
    fn geometry_mode_keeps_the_complement_of_the_cleared_flags() {
        let mode = |clear, set| {
            words(Command::GeometryMode {
                clear: GeometryMode::from_bits(clear),
                set: GeometryMode::from_bits(set),
            })
        };
        // gSPSetGeometryMode: nothing cleared.
        assert_eq!(mode(0, 0x400), (0xD9FF_FFFF, 0x400));
        // gSPClearGeometryMode.
        assert_eq!(mode(0x0020_0005, 0), (0xD9DF_FFFA, 0));
        // The first word has 24 bits of flags, the second the whole word.
        assert_eq!(mode(0xFFFF_FFFF, 0xFFFF_FFFF), (0xD900_0000, 0xFFFF_FFFF));
        assert_eq!(mode(0xFF00_0000, 1), (0xD9FF_FFFF, 1));
        assert_eq!(mode(0x0080_0000, 0), (0xD97F_FFFF, 0));
    }

    const ZERO: CombineCycle = CombineCycle {
        color: ColorCombine {
            a: ColorA::Combined,
            b: ColorB::Combined,
            c: ColorC::Combined,
            d: ColorD::Combined,
        },
        alpha: AlphaCombine {
            a: AlphaTerm::Combined,
            b: AlphaTerm::Combined,
            c: AlphaFactor::LodFraction,
            d: AlphaTerm::Combined,
        },
    };

    fn combine(first: CombineCycle, second: CombineCycle) -> (u32, u32) {
        words(Command::SetCombine(CombineMode { first, second }))
    }

    /// Each place alone, with its largest code, against the place's field.
    #[test]
    fn every_place_of_the_combiner_has_its_field() {
        assert_eq!(combine(ZERO, ZERO), (0xFC00_0000, 0));
        let color = |a, b, c, d| CombineCycle {
            color: ColorCombine { a, b, c, d },
            ..ZERO
        };
        let alpha = |a, b, c, d| CombineCycle {
            alpha: AlphaCombine { a, b, c, d },
            ..ZERO
        };
        let (a, b, c, d) = (
            ColorA::Combined,
            ColorB::Combined,
            ColorC::Combined,
            ColorD::Combined,
        );
        let (t, f) = (AlphaTerm::Combined, AlphaFactor::LodFraction);
        // Cycle 1.
        let first = |cycle| combine(cycle, ZERO);
        assert_eq!(first(color(ColorA::Zero, b, c, d)), (0xFCF0_0000, 0));
        assert_eq!(
            first(color(a, ColorB::Zero, c, d)),
            (0xFC00_0000, 0xF000_0000)
        );
        assert_eq!(first(color(a, b, ColorC::Zero, d)), (0xFC0F_8000, 0));
        assert_eq!(
            first(color(a, b, c, ColorD::Zero)),
            (0xFC00_0000, 0x0003_8000)
        );
        assert_eq!(first(alpha(AlphaTerm::Zero, t, f, t)), (0xFC00_7000, 0));
        assert_eq!(
            first(alpha(t, AlphaTerm::Zero, f, t)),
            (0xFC00_0000, 0x0000_7000)
        );
        assert_eq!(first(alpha(t, t, AlphaFactor::Zero, t)), (0xFC00_0E00, 0));
        assert_eq!(
            first(alpha(t, t, f, AlphaTerm::Zero)),
            (0xFC00_0000, 0x0000_0E00)
        );
        // Cycle 2.
        let second = |cycle| combine(ZERO, cycle);
        assert_eq!(second(color(ColorA::Zero, b, c, d)), (0xFC00_01E0, 0));
        assert_eq!(
            second(color(a, ColorB::Zero, c, d)),
            (0xFC00_0000, 0x0F00_0000)
        );
        assert_eq!(second(color(a, b, ColorC::Zero, d)), (0xFC00_001F, 0));
        assert_eq!(
            second(color(a, b, c, ColorD::Zero)),
            (0xFC00_0000, 0x0000_01C0)
        );
        assert_eq!(
            second(alpha(AlphaTerm::Zero, t, f, t)),
            (0xFC00_0000, 0x00E0_0000)
        );
        assert_eq!(
            second(alpha(t, AlphaTerm::Zero, f, t)),
            (0xFC00_0000, 0x0000_0038)
        );
        assert_eq!(
            second(alpha(t, t, AlphaFactor::Zero, t)),
            (0xFC00_0000, 0x001C_0000)
        );
        assert_eq!(
            second(alpha(t, t, f, AlphaTerm::Zero)),
            (0xFC00_0000, 0x0000_0007)
        );
    }

    /// The numbers of `G_CCMUX_*` and `G_ACMUX_*`, each in the lowest field
    /// of its kind.
    #[test]
    fn the_combiner_inputs_have_the_numbers_of_gbi() {
        assert_eq!(
            [
                ColorA::Combined,
                ColorA::Texel0,
                ColorA::Texel1,
                ColorA::Primitive,
                ColorA::Shade,
                ColorA::Environment,
                ColorA::One,
                ColorA::Noise,
                ColorA::Zero,
            ]
            .map(color_a_code),
            [0, 1, 2, 3, 4, 5, 6, 7, 15]
        );
        assert_eq!(
            [
                ColorB::Combined,
                ColorB::Texel0,
                ColorB::Texel1,
                ColorB::Primitive,
                ColorB::Shade,
                ColorB::Environment,
                ColorB::KeyCenter,
                ColorB::ConvertK4,
                ColorB::Zero,
            ]
            .map(color_b_code),
            [0, 1, 2, 3, 4, 5, 6, 7, 15]
        );
        assert_eq!(
            [
                ColorC::Combined,
                ColorC::Texel0,
                ColorC::Texel1,
                ColorC::Primitive,
                ColorC::Shade,
                ColorC::Environment,
                ColorC::KeyScale,
                ColorC::CombinedAlpha,
                ColorC::Texel0Alpha,
                ColorC::Texel1Alpha,
            ]
            .map(color_c_code),
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]
        );
        assert_eq!(
            [
                ColorC::PrimitiveAlpha,
                ColorC::ShadeAlpha,
                ColorC::EnvironmentAlpha,
                ColorC::LodFraction,
                ColorC::PrimitiveLodFraction,
                ColorC::ConvertK5,
                ColorC::Zero,
            ]
            .map(color_c_code),
            [10, 11, 12, 13, 14, 15, 31]
        );
        assert_eq!(
            [
                ColorD::Combined,
                ColorD::Texel0,
                ColorD::Texel1,
                ColorD::Primitive,
                ColorD::Shade,
                ColorD::Environment,
                ColorD::One,
                ColorD::Zero,
            ]
            .map(color_d_code),
            [0, 1, 2, 3, 4, 5, 6, 7]
        );
        assert_eq!(
            [
                AlphaTerm::Combined,
                AlphaTerm::Texel0,
                AlphaTerm::Texel1,
                AlphaTerm::Primitive,
                AlphaTerm::Shade,
                AlphaTerm::Environment,
                AlphaTerm::One,
                AlphaTerm::Zero,
            ]
            .map(alpha_term_code),
            [0, 1, 2, 3, 4, 5, 6, 7]
        );
        assert_eq!(
            [
                AlphaFactor::LodFraction,
                AlphaFactor::Texel0,
                AlphaFactor::Texel1,
                AlphaFactor::Primitive,
                AlphaFactor::Shade,
                AlphaFactor::Environment,
                AlphaFactor::PrimitiveLodFraction,
                AlphaFactor::Zero,
            ]
            .map(alpha_factor_code),
            [0, 1, 2, 3, 4, 5, 6, 7]
        );
    }

    #[test]
    fn the_other_mode_commands_name_their_field() {
        // The first word: 32 - shift - width in bits 8 to 15, width - 1 below.
        let cycle = |t| words(Command::SetCycleType(t));
        assert_eq!(cycle(CycleType::OneCycle), (0xE300_0A01, 0));
        assert_eq!(cycle(CycleType::TwoCycle), (0xE300_0A01, 0x0010_0000));
        assert_eq!(cycle(CycleType::Copy), (0xE300_0A01, 0x0020_0000));
        assert_eq!(cycle(CycleType::Fill), (0xE300_0A01, 0x0030_0000));
        let filter = |f| words(Command::SetTextureFilter(f));
        assert_eq!(filter(TextureFilter::Point), (0xE300_1201, 0));
        assert_eq!(filter(TextureFilter::Bilerp), (0xE300_1201, 0x2000));
        assert_eq!(filter(TextureFilter::Average), (0xE300_1201, 0x3000));
        let lut = |l| words(Command::SetTextureLut(l));
        assert_eq!(lut(TextureLut::None), (0xE300_1001, 0));
        assert_eq!(lut(TextureLut::Rgba16), (0xE300_1001, 0x8000));
        assert_eq!(lut(TextureLut::Ia16), (0xE300_1001, 0xC000));
        let perspective = |on| words(Command::SetTexturePerspective(on));
        assert_eq!(perspective(false), (0xE300_0C00, 0));
        assert_eq!(perspective(true), (0xE300_0C00, 0x0008_0000));
    }

    const NO_BLEND: Blend = Blend {
        first: BlendColor::Input,
        first_factor: BlendAlpha::Input,
        second: BlendColor::Input,
        second_factor: BlendWeight::OneMinusAlpha,
    };

    const NO_MODE: RenderMode = RenderMode {
        antialias: false,
        depth_compare: false,
        depth_update: false,
        image_read: false,
        color_on_coverage: false,
        coverage: CoverageMode::Clamp,
        depth_mode: DepthMode::Opaque,
        coverage_times_alpha: false,
        alpha_from_coverage: false,
        force_blend: false,
        first_cycle: NO_BLEND,
        second_cycle: NO_BLEND,
    };

    fn render_mode(mode: RenderMode) -> u32 {
        let (w0, w1) = words(Command::SetRenderMode(mode));
        assert_eq!(w0, 0xE200_001C);
        w1
    }

    #[test]
    fn every_flag_of_the_render_mode_has_its_bit() {
        assert_eq!(render_mode(NO_MODE), 0);
        type Set = fn(&mut RenderMode);
        let flags: [(Set, u32); 7] = [
            (|m| m.antialias = true, 0x0008),
            (|m| m.depth_compare = true, 0x0010),
            (|m| m.depth_update = true, 0x0020),
            (|m| m.image_read = true, 0x0040),
            (|m| m.color_on_coverage = true, 0x0080),
            (|m| m.coverage_times_alpha = true, 0x1000),
            (|m| m.alpha_from_coverage = true, 0x2000),
        ];
        for (set, bit) in flags {
            let mut mode = NO_MODE;
            set(&mut mode);
            assert_eq!(render_mode(mode), bit);
        }
        let force = RenderMode {
            force_blend: true,
            ..NO_MODE
        };
        assert_eq!(render_mode(force), 0x4000);
        for (coverage, bits) in [
            (CoverageMode::Clamp, 0),
            (CoverageMode::Wrap, 0x100),
            (CoverageMode::Full, 0x200),
            (CoverageMode::Save, 0x300),
        ] {
            assert_eq!(
                render_mode(RenderMode {
                    coverage,
                    ..NO_MODE
                }),
                bits
            );
        }
        for (depth_mode, bits) in [
            (DepthMode::Opaque, 0),
            (DepthMode::Interpenetrating, 0x400),
            (DepthMode::Translucent, 0x800),
            (DepthMode::Decal, 0xC00),
        ] {
            assert_eq!(
                render_mode(RenderMode {
                    depth_mode,
                    ..NO_MODE
                }),
                bits
            );
        }
    }

    #[test]
    fn every_input_of_the_blender_has_its_field() {
        let first = |blend| {
            render_mode(RenderMode {
                first_cycle: blend,
                ..NO_MODE
            })
        };
        let second = |blend| {
            render_mode(RenderMode {
                second_cycle: blend,
                ..NO_MODE
            })
        };
        let fog_first = Blend {
            first: BlendColor::Fog,
            ..NO_BLEND
        };
        let zero_factor = Blend {
            first_factor: BlendAlpha::Zero,
            ..NO_BLEND
        };
        let fog_second = Blend {
            second: BlendColor::Fog,
            ..NO_BLEND
        };
        let zero_weight = Blend {
            second_factor: BlendWeight::Zero,
            ..NO_BLEND
        };
        assert_eq!(first(fog_first), 0xC000_0000);
        assert_eq!(first(zero_factor), 0x0C00_0000);
        assert_eq!(first(fog_second), 0x00C0_0000);
        assert_eq!(first(zero_weight), 0x000C_0000);
        assert_eq!(second(fog_first), 0x3000_0000);
        assert_eq!(second(zero_factor), 0x0300_0000);
        assert_eq!(second(fog_second), 0x0030_0000);
        assert_eq!(second(zero_weight), 0x0003_0000);
        // The codes of the inputs, in the lowest field.
        let color = |c| {
            second(Blend {
                second: c,
                ..NO_BLEND
            }) >> 20
        };
        assert_eq!(
            [
                BlendColor::Input,
                BlendColor::Memory,
                BlendColor::Blend,
                BlendColor::Fog
            ]
            .map(color),
            [0, 1, 2, 3]
        );
        let alpha = |a| {
            second(Blend {
                first_factor: a,
                ..NO_BLEND
            }) >> 24
        };
        assert_eq!(
            [
                BlendAlpha::Input,
                BlendAlpha::Fog,
                BlendAlpha::Shade,
                BlendAlpha::Zero
            ]
            .map(alpha),
            [0, 1, 2, 3]
        );
        let weight = |w| {
            second(Blend {
                second_factor: w,
                ..NO_BLEND
            }) >> 16
        };
        assert_eq!(
            [
                BlendWeight::OneMinusAlpha,
                BlendWeight::Memory,
                BlendWeight::One,
                BlendWeight::Zero
            ]
            .map(weight),
            [0, 1, 2, 3]
        );
    }

    /// The presets against the values of the macros of `gbi.h`:
    /// `G_RM_XLU_SURF | G_RM_XLU_SURF2` and `G_RM_PASS`.
    #[test]
    fn the_render_mode_presets_are_those_of_gbi() {
        assert_eq!(render_mode(RenderMode::TRANSLUCENT_SURFACE), 0x0050_4240);
        let pass = RenderMode {
            first_cycle: Blend::PASS,
            ..NO_MODE
        };
        assert_eq!(render_mode(pass), 0x0C08_0000);
    }

    #[test]
    fn the_prim_colour_has_a_byte_per_field() {
        let color = |min_level, lod_fraction, color| {
            words(Command::SetPrimColor {
                min_level,
                lod_fraction,
                color,
            })
        };
        assert_eq!(color(0, 0, Rgba8::new(0, 0, 0, 0)), (0xFA00_0000, 0));
        assert_eq!(color(0xFF, 0, Rgba8::new(0, 0, 0, 0)), (0xFA00_FF00, 0));
        assert_eq!(color(0, 0xFF, Rgba8::new(0, 0, 0, 0)), (0xFA00_00FF, 0));
        assert_eq!(
            color(0, 0, Rgba8::new(0xFF, 0, 0, 0)),
            (0xFA00_0000, 0xFF00_0000)
        );
        assert_eq!(
            color(0, 0, Rgba8::new(0, 0xFF, 0, 0)),
            (0xFA00_0000, 0x00FF_0000)
        );
        assert_eq!(
            color(0, 0, Rgba8::new(0, 0, 0xFF, 0)),
            (0xFA00_0000, 0x0000_FF00)
        );
        assert_eq!(
            color(0, 0, Rgba8::new(0, 0, 0, 0xFF)),
            (0xFA00_0000, 0x0000_00FF)
        );
        assert_eq!(
            color(1, 2, Rgba8::new(3, 4, 5, 6)),
            (0xFA00_0102, 0x0304_0506)
        );
    }

    #[test]
    fn the_scissor_has_12_bits_per_edge() {
        let zero = ScreenCoord::from_quarters(0);
        let full = ScreenCoord::from_quarters(0xFFF);
        let scissor = |mode, left, top, right, bottom| {
            words(Command::SetScissor {
                mode,
                left,
                top,
                right,
                bottom,
            })
        };
        let none = ScissorMode::NonInterlace;
        assert_eq!(scissor(none, zero, zero, zero, zero), (0xED00_0000, 0));
        assert_eq!(scissor(none, full, zero, zero, zero), (0xEDFF_F000, 0));
        assert_eq!(scissor(none, zero, full, zero, zero), (0xED00_0FFF, 0));
        assert_eq!(
            scissor(none, zero, zero, full, zero),
            (0xED00_0000, 0x00FF_F000)
        );
        assert_eq!(
            scissor(none, zero, zero, zero, full),
            (0xED00_0000, 0x0000_0FFF)
        );
        assert_eq!(
            scissor(ScissorMode::EvenInterlace, zero, zero, zero, zero),
            (0xED00_0000, 0x0200_0000)
        );
        assert_eq!(
            scissor(ScissorMode::OddInterlace, zero, zero, zero, zero),
            (0xED00_0000, 0x0300_0000)
        );
        // 304 by 228 pixels.
        assert_eq!(
            scissor(
                none,
                zero,
                zero,
                ScreenCoord::from_pixels(304.0),
                ScreenCoord::from_pixels(228.0)
            ),
            (0xED00_0000, 0x004C_0390)
        );
    }

    #[test]
    fn the_fill_colour_is_two_pixels() {
        let fill = |color| words(Command::SetFillColor(color)).1;
        assert_eq!(
            words(Command::SetFillColor(FillColor::Depth(
                DepthPixel::FARTHEST
            ))),
            (0xF700_0000, 0xFFFC_FFFC)
        );
        assert_eq!(fill(FillColor::Depth(DepthPixel::new(0, 0))), 0);
        assert_eq!(fill(FillColor::Depth(DepthPixel::new(0, 3))), 0x0003_0003);
        assert_eq!(fill(FillColor::Depth(DepthPixel::new(1, 0))), 0x0004_0004);
        let color = |r, g, b, a| fill(FillColor::Color(Rgba5551::new(r, g, b, a)));
        assert_eq!(color(0, 0, 0, false), 0);
        assert_eq!(color(0, 0, 0, true), 0x0001_0001);
        assert_eq!(color(31, 0, 0, false), 0xF800_F800);
        assert_eq!(color(0, 31, 0, false), 0x07C0_07C0);
        assert_eq!(color(0, 0, 31, false), 0x003E_003E);
        assert_eq!(color(1, 1, 1, true), 0x0843_0843);
    }

    #[test]
    fn the_fill_rectangle_has_its_far_corner_first() {
        let zero = ScreenCoord::from_quarters(0);
        let full = ScreenCoord::from_quarters(0xFFF);
        let rectangle = |left, top, right, bottom| {
            words(Command::FillRectangle {
                left,
                top,
                right,
                bottom,
            })
        };
        assert_eq!(rectangle(zero, zero, zero, zero), (0xF600_0000, 0));
        assert_eq!(
            rectangle(full, zero, zero, zero),
            (0xF600_0000, 0x00FF_F000)
        );
        assert_eq!(
            rectangle(zero, full, zero, zero),
            (0xF600_0000, 0x0000_0FFF)
        );
        assert_eq!(rectangle(zero, zero, full, zero), (0xF6FF_F000, 0));
        assert_eq!(rectangle(zero, zero, zero, full), (0xF600_0FFF, 0));
        // Whole pixels start at bit 2 of each field (gDPFillRectangle).
        let px = ScreenCoord::from_whole_pixels;
        assert_eq!(
            rectangle(px(1), px(2), px(303), px(227)),
            (0xF64B_C38C, 0x0000_4008)
        );
    }

    #[test]
    fn an_image_has_its_format_size_and_width() {
        let image = Address::Image(ImageHandle(1));
        let color = |format, size, width| {
            let (w0, address) = with_address(Command::SetColorImage {
                format,
                size,
                width,
                image,
            });
            assert_eq!(address, image);
            w0
        };
        let (rgba, bits4) = (ImageFormat::Rgba, PixelSize::Bits4);
        assert_eq!(color(rgba, bits4, 1), 0xFF00_0000);
        assert_eq!(color(ImageFormat::Yuv, bits4, 1), 0xFF20_0000);
        assert_eq!(color(ImageFormat::ColorIndex, bits4, 1), 0xFF40_0000);
        assert_eq!(color(ImageFormat::IntensityAlpha, bits4, 1), 0xFF60_0000);
        assert_eq!(color(ImageFormat::Intensity, bits4, 1), 0xFF80_0000);
        assert_eq!(color(rgba, PixelSize::Bits8, 1), 0xFF08_0000);
        assert_eq!(color(rgba, PixelSize::Bits16, 1), 0xFF10_0000);
        assert_eq!(color(rgba, PixelSize::Bits32, 1), 0xFF18_0000);
        // The width minus one, in 12 bits.
        assert_eq!(color(rgba, bits4, 304), 0xFF00_012F);
        assert_eq!(color(rgba, bits4, 4096), 0xFF00_0FFF);
        assert_eq!(color(rgba, bits4, 0), 0xFF00_0FFF);
        assert_eq!(color(rgba, bits4, 4097), 0xFF00_0000);
        assert_eq!(color(rgba, bits4, 0xFFFF), 0xFF00_0FFE);
        // The frame buffer of the game.
        assert_eq!(color(rgba, PixelSize::Bits16, 304), 0xFF10_012F);
        // The depth image has no format, size or width.
        assert_eq!(
            with_address(Command::SetDepthImage(image)),
            (0xFE00_0000, image)
        );
    }

    #[test]
    fn a_viewport_is_moved_with_its_length_and_index() {
        let viewport = Address::Viewport {
            slot: ViewportSlot::new(3),
        };
        assert_eq!(
            with_address(Command::SetViewport(viewport)),
            (0xDC08_0008, viewport)
        );
    }

    #[test]
    fn a_texture_image_is_an_image_command() {
        let image = Address::Image(ImageHandle(1));
        assert_eq!(
            with_address(Command::SetTextureImage {
                format: ImageFormat::Rgba,
                size: PixelSize::Bits16,
                width: 304,
                image,
            }),
            (0xFD10_012F, image)
        );
        assert_eq!(
            with_address(Command::SetTextureImage {
                format: ImageFormat::Intensity,
                size: PixelSize::Bits4,
                width: 0,
                image,
            }),
            (0xFD80_0FFF, image)
        );
    }

    #[test]
    fn every_field_of_a_tile_has_its_place() {
        let none = TileWrap::default();
        let tile = |format, size, line, memory_offset, tile, palette, t, s| {
            words(Command::SetTile {
                format,
                size,
                line,
                memory_offset,
                tile,
                palette,
                t,
                s,
            })
        };
        let (rgba, bits4, render) = (ImageFormat::Rgba, PixelSize::Bits4, TileIndex::RENDER);
        assert_eq!(
            tile(rgba, bits4, 0, 0, render, 0, none, none),
            (0xF500_0000, 0)
        );
        assert_eq!(
            tile(ImageFormat::Intensity, bits4, 0, 0, render, 0, none, none),
            (0xF580_0000, 0)
        );
        assert_eq!(
            tile(rgba, PixelSize::Bits32, 0, 0, render, 0, none, none),
            (0xF518_0000, 0)
        );
        // The line and the offset in texture memory: 9 bits each.
        assert_eq!(
            tile(rgba, bits4, 0x1FF, 0, render, 0, none, none),
            (0xF503_FE00, 0)
        );
        assert_eq!(
            tile(rgba, bits4, 0x200, 0, render, 0, none, none),
            (0xF500_0000, 0)
        );
        assert_eq!(
            tile(rgba, bits4, 0, 0x1FF, render, 0, none, none),
            (0xF500_01FF, 0)
        );
        assert_eq!(
            tile(rgba, bits4, 0, 0x200, render, 0, none, none),
            (0xF500_0000, 0)
        );
        assert_eq!(
            tile(rgba, bits4, 0, 0, TileIndex::LOAD, 0, none, none),
            (0xF500_0000, 0x0700_0000)
        );
        assert_eq!(
            tile(rgba, bits4, 0, 0, render, 15, none, none),
            (0xF500_0000, 0x00F0_0000)
        );
        assert_eq!(
            tile(rgba, bits4, 0, 0, render, 16, none, none),
            (0xF500_0000, 0)
        );
        let wrap = |mirror, clamp, mask, shift| TileWrap {
            mirror,
            clamp,
            mask,
            shift,
        };
        let t = |wrap| tile(rgba, bits4, 0, 0, render, 0, wrap, none).1;
        let s = |wrap| tile(rgba, bits4, 0, 0, render, 0, none, wrap).1;
        assert_eq!(t(wrap(true, false, 0, 0)), 0x0004_0000);
        assert_eq!(t(wrap(false, true, 0, 0)), 0x0008_0000);
        assert_eq!(t(wrap(false, false, 15, 0)), 0x0003_C000);
        assert_eq!(t(wrap(false, false, 16, 0)), 0);
        assert_eq!(t(wrap(false, false, 0, 15)), 0x0000_3C00);
        assert_eq!(t(wrap(false, false, 0, 16)), 0);
        assert_eq!(s(wrap(true, false, 0, 0)), 0x0000_0100);
        assert_eq!(s(wrap(false, true, 0, 0)), 0x0000_0200);
        assert_eq!(s(wrap(false, false, 15, 0)), 0x0000_00F0);
        assert_eq!(s(wrap(false, false, 16, 0)), 0);
        assert_eq!(s(wrap(false, false, 0, 15)), 0x0000_000F);
        assert_eq!(s(wrap(false, false, 0, 16)), 0);
        assert_eq!(t(TileWrap::CLAMP), 0x0008_0000);
        // The load tile of a 32-texel line of 16-bit texels, clamped.
        assert_eq!(
            tile(
                rgba,
                PixelSize::Bits16,
                8,
                0,
                TileIndex::LOAD,
                0,
                TileWrap::CLAMP,
                TileWrap::CLAMP
            ),
            (0xF510_1000, 0x0708_0200)
        );
    }

    #[test]
    fn the_tile_rectangles_have_12_bits_per_edge() {
        let edges = |left, top, right, bottom| {
            let [left, top, right, bottom] =
                [left, top, right, bottom].map(TexelCoord::from_texels);
            (
                words(Command::LoadTile {
                    tile: TileIndex::RENDER,
                    left,
                    top,
                    right,
                    bottom,
                }),
                words(Command::SetTileSize {
                    tile: TileIndex::RENDER,
                    left,
                    top,
                    right,
                    bottom,
                }),
            )
        };
        assert_eq!(edges(0, 0, 0, 0), ((0xF400_0000, 0), (0xF200_0000, 0)));
        assert_eq!(edges(1023, 0, 0, 0).0, (0xF4FF_C000, 0));
        assert_eq!(edges(0, 1023, 0, 0).0, (0xF400_0FFC, 0));
        assert_eq!(edges(0, 0, 1023, 0).0, (0xF400_0000, 0x00FF_C000));
        assert_eq!(edges(0, 0, 0, 1023).0, (0xF400_0000, 0x0000_0FFC));
        // A texel past 1023 wraps.
        assert_eq!(edges(1024, 1025, -1, 0).0, (0xF400_0004, 0x00FF_C000));
        assert_eq!(edges(32, 64, 63, 95).1, (0xF208_0100, 0x000F_C17C));
        assert_eq!(
            words(Command::LoadTile {
                tile: TileIndex::LOAD,
                left: TexelCoord::from_texels(0),
                top: TexelCoord::from_texels(0),
                right: TexelCoord::from_texels(0),
                bottom: TexelCoord::from_texels(0),
            }),
            (0xF400_0000, 0x0700_0000)
        );
        assert_eq!(words(Command::LoadSync), (0xE600_0000, 0));
    }

    #[test]
    fn a_texture_rectangle_is_three_commands() {
        let quarters = ScreenCoord::from_quarters;
        let rectangle = |tile, edges: [u16; 4], s, t, ds_dx, dt_dy| {
            let command = Command::TextureRectangle {
                tile,
                left: quarters(edges[0]),
                top: quarters(edges[1]),
                right: quarters(edges[2]),
                bottom: quarters(edges[3]),
                s,
                t,
                ds_dx,
                dt_dy,
            };
            let all: Vec<Encoded> = encode(&command).collect();
            assert_eq!(all.len(), command.slots());
            assert_eq!(all[0], encode_one(&command));
            all.iter()
                .map(|encoded| match encoded.w1 {
                    Operand::Data(w1) => (encoded.w0, w1),
                    Operand::Address(_) => panic!("{encoded:?}"),
                })
                .collect::<Vec<_>>()
        };
        let render = TileIndex::RENDER;
        assert_eq!(
            rectangle(render, [0; 4], 0, 0, 0, 0),
            [(0xE400_0000, 0), (0xE100_0000, 0), (0xF100_0000, 0)]
        );
        assert_eq!(
            rectangle(render, [0xFFF, 0, 0, 0], 0, 0, 0, 0)[0],
            (0xE400_0000, 0x00FF_F000)
        );
        assert_eq!(
            rectangle(render, [0, 0xFFF, 0, 0], 0, 0, 0, 0)[0],
            (0xE400_0000, 0x0000_0FFF)
        );
        assert_eq!(
            rectangle(render, [0, 0, 0xFFF, 0], 0, 0, 0, 0)[0],
            (0xE4FF_F000, 0)
        );
        assert_eq!(
            rectangle(render, [0, 0, 0, 0xFFF], 0, 0, 0, 0)[0],
            (0xE400_0FFF, 0)
        );
        assert_eq!(
            rectangle(TileIndex::LOAD, [0; 4], 0, 0, 0, 0)[0],
            (0xE400_0000, 0x0700_0000)
        );
        assert_eq!(
            rectangle(render, [0; 4], -1, 0, 0, 0)[1],
            (0xE100_0000, 0xFFFF_0000)
        );
        assert_eq!(
            rectangle(render, [0; 4], 0, -1, 0, 0)[1],
            (0xE100_0000, 0x0000_FFFF)
        );
        assert_eq!(
            rectangle(render, [0; 4], 0, 0, i16::MIN, 0)[2],
            (0xF100_0000, 0x8000_0000)
        );
        assert_eq!(
            rectangle(render, [0; 4], 0, 0, 0, 0x7FFF)[2],
            (0xF100_0000, 0x0000_7FFF)
        );
        // One texel per pixel from texel (32, 64).
        assert_eq!(
            rectangle(render, [128, 256, 256, 384], 1024, 2048, 1024, 1024),
            [
                (0xE410_0180, 0x0008_0100),
                (0xE100_0000, 0x0400_0800),
                (0xF100_0000, 0x0400_0400)
            ]
        );
        assert_eq!(encode(&Command::PipeSync).count(), 1);
    }

    #[test]
    fn a_matrix_is_its_integer_parts_and_then_its_fractions() {
        let mut matrix = FixedPointMatrix {
            elements: [[0; 4]; 4],
        };
        assert_eq!(matrix_words(&matrix), [0; 16]);
        // Element [0][0]: the high half of word 0 and of word 8.
        matrix.elements[0][0] = 0x1234_5678;
        // Element [0][1]: the low halves.
        matrix.elements[0][1] = -1;
        // Elements [3][2] and [3][3]: the last word of each half.
        matrix.elements[3][2] = 0x0001_0000;
        matrix.elements[3][3] = 0x7FFF_8000;
        // Element [1][2]: word 3.
        matrix.elements[1][2] = i32::MIN;
        let words = matrix_words(&matrix);
        assert_eq!(words[0], 0x1234_FFFF);
        assert_eq!(words[8], 0x5678_FFFF);
        assert_eq!(words[3], 0x8000_0000);
        assert_eq!(words[11], 0);
        assert_eq!(words[7], 0x0001_7FFF);
        assert_eq!(words[15], 0x0000_8000);
        assert_eq!(words[1], 0);
    }

    #[test]
    fn a_viewport_is_its_scale_and_then_its_translation() {
        let viewport = RspViewport {
            scale: [1, 2, 3, 4],
            translate: [-5, 6, 7, 8],
        };
        assert_eq!(viewport_halfwords(&viewport), [1, 2, 3, 4, -5, 6, 7, 8]);
    }

    #[test]
    fn a_popped_matrix_is_its_bytes() {
        assert_eq!(words(Command::PopMatrix { count: 1 }), (0xD838_0002, 64));
        assert_eq!(words(Command::PopMatrix { count: 3 }), (0xD838_0002, 192));
        assert_eq!(
            words(Command::PopMatrix { count: 255 }),
            (0xD838_0002, 255 * 64)
        );
    }

    #[test]
    fn a_tile_sync_is_a_command_without_parameters() {
        assert_eq!(words(Command::TileSync), (0xE800_0000, 0));
    }

    #[test]
    fn a_block_load_has_its_fields_and_limits_the_last_texel() {
        let load = |tile, left, top, last, dxt| {
            words(Command::load_block(
                TileIndex::new(tile),
                left,
                top,
                last,
                dxt,
            ))
        };
        // Each field alone at its largest value.
        assert_eq!(load(0, 0xFFF, 0, 0, 0), (0xF3FF_F000, 0));
        assert_eq!(load(0, 0, 0xFFF, 0, 0), (0xF300_0FFF, 0));
        assert_eq!(load(7, 0, 0, 0, 0), (0xF300_0000, 0x0700_0000));
        assert_eq!(load(0, 0, 0, 2047, 0), (0xF300_0000, 0x007F_F000));
        assert_eq!(load(0, 0, 0, 0, 0xFFF), (0xF300_0000, 0x0000_0FFF));
        // The last texel is limited to 2047, the others wrap at 12 bits.
        assert_eq!(load(0, 0, 0, 5000, 0), (0xF300_0000, 0x007F_F000));
        assert_eq!(load(0, 0x1000, 0x1001, 0, 0x1002), (0xF300_0001, 2));
        // A negative count is the macro's `_SHIFTL(-1, 12, 12)`.
        assert_eq!(load(0, 0, 0, -1, 0), (0xF300_0000, 0x00FF_F000));
    }

    #[test]
    fn a_palette_load_has_its_tile_and_count() {
        let load = |tile, count| {
            words(Command::LoadTlut {
                tile: TileIndex::new(tile),
                count,
            })
        };
        assert_eq!(load(0, 0), (0xF000_0000, 0));
        assert_eq!(load(7, 0), (0xF000_0000, 0x0700_0000));
        assert_eq!(load(0, 15), (0xF000_0000, 15 << 14));
        assert_eq!(load(0, 255), (0xF000_0000, 255 << 14));
        assert_eq!(load(0, 1023), (0xF000_0000, 1023 << 14));
        // Ten bits.
        assert_eq!(load(0, 1024), (0xF000_0000, 0));
    }

    #[test]
    fn the_environment_and_the_blend_colour_have_a_byte_per_field() {
        let color = Rgba8::new(0x11, 0x22, 0x33, 0x44);
        assert_eq!(
            words(Command::SetEnvColor(color)),
            (0xFB00_0000, 0x1122_3344)
        );
        assert_eq!(
            words(Command::SetBlendColor(color)),
            (0xF900_0000, 0x1122_3344)
        );
        for (r, g, b, a, word) in [
            (0xFF, 0, 0, 0, 0xFF00_0000),
            (0, 0xFF, 0, 0, 0x00FF_0000),
            (0, 0, 0xFF, 0, 0x0000_FF00),
            (0, 0, 0, 0xFF, 0x0000_00FF),
        ] {
            let color = Rgba8::new(r, g, b, a);
            assert_eq!(words(Command::SetEnvColor(color)), (0xFB00_0000, word));
            assert_eq!(words(Command::SetBlendColor(color)), (0xF900_0000, word));
        }
    }

    #[test]
    fn the_fog_colour_has_a_byte_per_field() {
        let color = Rgba8::new(0x11, 0x22, 0x33, 0x44);
        assert_eq!(
            words(Command::SetFogColor(color)),
            (0xF800_0000, 0x1122_3344)
        );
        for (r, g, b, a, word) in [
            (0xFF, 0, 0, 0, 0xFF00_0000),
            (0, 0xFF, 0, 0, 0x00FF_0000),
            (0, 0, 0xFF, 0, 0x0000_FF00),
            (0, 0, 0, 0xFF, 0x0000_00FF),
        ] {
            let color = Rgba8::new(r, g, b, a);
            assert_eq!(words(Command::SetFogColor(color)), (0xF800_0000, word));
        }
    }

    #[test]
    fn the_fog_factor_is_a_move_word_with_two_halves() {
        let factor = |multiplier, offset| words(Command::SetFogFactor { multiplier, offset });
        assert_eq!(factor(0, 0), (0xDB08_0000, 0));
        assert_eq!(factor(0x7FFF, 0), (0xDB08_0000, 0x7FFF_0000));
        assert_eq!(factor(0, 0x7FFF), (0xDB08_0000, 0x0000_7FFF));
        assert_eq!(factor(-1, 0), (0xDB08_0000, 0xFFFF_0000));
        assert_eq!(factor(0, -1), (0xDB08_0000, 0x0000_FFFF));
        assert_eq!(factor(-0x7FFF, 0x1234), (0xDB08_0000, 0x8001_1234));
    }

    #[test]
    fn the_alpha_compare_is_a_field_of_the_low_other_mode_word() {
        let mode = |mode| words(Command::SetAlphaCompare(mode));
        assert_eq!(mode(AlphaCompare::None), (0xE2001E01, 0));
        assert_eq!(mode(AlphaCompare::Threshold), (0xE2001E01, 1));
        assert_eq!(mode(AlphaCompare::Dither), (0xE2001E01, 3));
    }

    #[test]
    fn the_pipeline_mode_is_one_bit_of_the_high_other_mode_word() {
        let mode = |mode| words(Command::SetPipelineMode(mode));
        assert_eq!(mode(PipelineMode::ManyPrimitives), (0xE300_0800, 0));
        assert_eq!(mode(PipelineMode::OnePrimitive), (0xE300_0800, 0x0080_0000));
    }

    #[test]
    fn a_look_at_loads_a_light_at_the_offset_of_its_axis() {
        let light = Address::LookAtRing {
            slot: 3,
            axis: LookAtAxis::X,
        };
        let look_at = |axis| encode_one(&Command::SetLookAt { axis, light });
        let x = look_at(LookAtAxis::X);
        let y = look_at(LookAtAxis::Y);
        assert_eq!((x.w0, x.w1), (0xDC08_000A, Operand::Address(light)));
        assert_eq!((y.w0, y.w1), (0xDC08_030A, Operand::Address(light)));
    }

    #[test]
    fn the_colour_dither_is_a_field_of_the_high_other_mode_word() {
        let mode = |mode| words(Command::SetColorDither(mode));
        assert_eq!(mode(ColorDither::MagicSquare), (0xE300_1801, 0));
        assert_eq!(mode(ColorDither::Bayer), (0xE300_1801, 0x40));
        assert_eq!(mode(ColorDither::Noise), (0xE300_1801, 0x80));
        assert_eq!(mode(ColorDither::Disabled), (0xE300_1801, 0xC0));
    }
    #[test]
    fn the_texture_command_packs_its_scales_level_tile_and_switch() {
        let texture = |scale_s, scale_t, level, tile, on| {
            words(Command::Texture {
                scale_s,
                scale_t,
                level,
                tile: TileIndex::new(tile),
                on,
            })
        };
        assert_eq!(texture(0, 0, 0, 0, false), (0xD700_0000, 0));
        assert_eq!(texture(0, 0, 0, 0, true), (0xD700_0002, 0));
        assert_eq!(
            texture(0x8000, 0x8000, 0, 0, true),
            (0xD700_0002, 0x8000_8000)
        );
        assert_eq!(texture(0xFFFF, 0, 0, 0, false), (0xD700_0000, 0xFFFF_0000));
        assert_eq!(texture(0, 0xFFFF, 0, 0, false), (0xD700_0000, 0x0000_FFFF));
        assert_eq!(texture(0, 0, 7, 0, false), (0xD700_3800, 0));
        assert_eq!(texture(0, 0, 0, 7, false), (0xD700_0700, 0));
    }

    #[test]
    fn the_texture_lod_is_a_field_of_the_high_other_mode_word() {
        let mode = |mode| words(Command::SetTextureLod(mode));
        assert_eq!(mode(TextureLod::Tile), (0xE300_0F00, 0));
        assert_eq!(mode(TextureLod::LevelOfDetail), (0xE300_0F00, 0x1_0000));
    }

    #[test]
    fn vertices_are_loaded_with_a_count_and_a_first_index() {
        let vertices = Address::Frame {
            buffer: FrameBuffer::Vertices,
            offset: 0x20,
        };
        let load = |count, first| {
            with_address(Command::LoadVertices {
                vertices,
                count,
                first,
            })
        };
        assert_eq!(load(8, 0), (0x0100_8010, vertices));
        assert_eq!(load(1, 0), (0x0100_1002, vertices));
        assert_eq!(load(0xFF, 0), (0x010F_F0FE, vertices));
        assert_eq!(load(32, 0), (0x0102_0040, vertices));
        // `v0 + n` keeps seven bits.
        assert_eq!(load(4, 60), (0x0100_4080, vertices));
    }

    #[test]
    fn two_triangles_are_six_corners_times_two() {
        let triangles = |first, second| words(Command::Triangles2 { first, second });
        assert_eq!(triangles([0, 1, 3], [0, 3, 2]), (0x0600_0206, 0x0000_0604));
        assert_eq!(triangles([7, 4, 5], [6, 4, 7]), (0x060E_080A, 0x000C_080E));
        assert_eq!(
            triangles([31, 0, 0], [0, 0, 31]),
            (0x063E_0000, 0x0000_003E)
        );
        // An index keeps the eight bits of its double.
        assert_eq!(
            triangles([127, 0, 0], [0, 127, 0]),
            (0x06FE_0000, 0x0000_FE00)
        );
        assert_eq!(triangles([0, 0, 128], [0, 128, 0]), (0x0600_0000, 0));
    }

    #[test]
    fn the_lod_flag_is_a_geometry_mode_bit() {
        let clear = |flag| {
            words(Command::GeometryMode {
                clear: flag,
                set: GeometryMode::NONE,
            })
        };
        assert_eq!(clear(GeometryMode::LOD), (0xD9EF_FFFF, 0));
    }

    #[test]
    fn a_place_in_an_image_is_an_image_and_an_offset() {
        let at = Address::ImageAt {
            image: ImageHandle(0x8030_0000),
            offset: 0x1234,
        };
        let command = Command::SetTextureImage {
            format: ImageFormat::Rgba,
            size: PixelSize::Bits16,
            width: 304,
            image: at,
        };
        assert_eq!(with_address(command), (0xFD10_012F, at));
    }
}
