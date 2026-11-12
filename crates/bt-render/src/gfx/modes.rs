//! The modes, formats and small values that display-list commands carry.
//!
//! Each type holds what a field of a command means, not its bits: the
//! numbers and positions of `gbi.h` are in the encoding
//! ([`gbi`](super::gbi)). The one exception is [`GeometryMode`], a set of
//! flags that the game itself passes around as a word.

use bt_core::math::color::Rgb8;
use bt_core::math::float::truncate_to_i32;

/// How many passes the RDP makes over a pixel (`G_CYC_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleType {
    /// One combiner and blender pass (`G_CYC_1CYCLE`).
    OneCycle,
    /// Two passes (`G_CYC_2CYCLE`).
    TwoCycle,
    /// Texels are copied to the image unchanged (`G_CYC_COPY`).
    Copy,
    /// The fill colour is written (`G_CYC_FILL`).
    Fill,
}

/// What the RDP does with the alpha of a pixel before it is written
/// (`G_AC_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaCompare {
    /// No alpha test (`G_AC_NONE`).
    None,
    /// A pixel whose alpha is below the blend colour's alpha is dropped
    /// (`G_AC_THRESHOLD`).
    Threshold,
    /// A pixel whose alpha is below a random value is dropped
    /// (`G_AC_DITHER`).
    Dither,
}

/// How the RDP dithers the colour of a pixel when it writes a 16-bit
/// colour (`G_CD_*`, the RGB dither field of `gDPSetColorDither`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorDither {
    /// A magic square (`G_CD_MAGICSQ`).
    MagicSquare,
    /// A Bayer matrix (`G_CD_BAYER`).
    Bayer,
    /// Noise (`G_CD_NOISE`).
    Noise,
    /// No dither (`G_CD_DISABLE`).
    Disabled,
}

/// How the RDP handles state changes between primitives (`G_PM_*`, the
/// pipeline field of `gDPPipelineMode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineMode {
    /// The RDP may keep several primitives in its pipeline
    /// (`G_PM_NPRIMITIVE`).
    ManyPrimitives,
    /// The RDP finishes one primitive before it takes the next
    /// (`G_PM_1PRIMITIVE`).
    OnePrimitive,
}

/// Which light of a look-at a command loads (`G_MVO_LOOKATX`,
/// `G_MVO_LOOKATY`): the look-at holds two lights, whose directions are the
/// x and y axes of the view that environment mapping uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookAtAxis {
    /// The light of the x axis (`gSPLookAtX`).
    X,
    /// The light of the y axis (`gSPLookAtY`).
    Y,
}

/// How texels are sampled (`G_TF_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureFilter {
    /// The nearest texel (`G_TF_POINT`).
    Point,
    /// The N64's three-point bilinear filter (`G_TF_BILERP`).
    Bilerp,
    /// The average of four texels (`G_TF_AVERAGE`).
    Average,
}

/// The colour look-up table of indexed textures (`G_TT_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureLut {
    /// No look-up table (`G_TT_NONE`).
    None,
    /// A table of 16-bit RGBA colours (`G_TT_RGBA16`).
    Rgba16,
    /// A table of 16-bit intensity and alpha values (`G_TT_IA16`).
    Ia16,
}

/// How the RDP chooses the level of a texture (`G_TL_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureLod {
    /// The tile named in the primitive is used as it is (`G_TL_TILE`).
    Tile,
    /// The tile is chosen by the level of detail (`G_TL_LOD`).
    LevelOfDetail,
}

/// Which lines of the picture a scissor lets through (`G_SC_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScissorMode {
    /// Every line (`G_SC_NON_INTERLACE`).
    NonInterlace,
    /// Even lines only (`G_SC_EVEN_INTERLACE`).
    EvenInterlace,
    /// Odd lines only (`G_SC_ODD_INTERLACE`).
    OddInterlace,
}

/// Which of the RSP's two matrix stacks a matrix command works on
/// (`G_MTX_MODELVIEW`, `G_MTX_PROJECTION`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatrixTarget {
    /// The model-view stack (`G_MTX_MODELVIEW`).
    ModelView,
    /// The projection matrix (`G_MTX_PROJECTION`).
    Projection,
}

/// What a matrix command does with the top of its stack (`G_MTX_MUL`,
/// `G_MTX_LOAD`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatrixOperation {
    /// The top is multiplied by the matrix (`G_MTX_MUL`).
    Multiply,
    /// The matrix replaces the top (`G_MTX_LOAD`).
    Load,
}

/// The format of an image (`G_IM_FMT_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    /// Red, green, blue and alpha.
    Rgba,
    /// Luminance and chrominance.
    Yuv,
    /// Indices into a look-up table.
    ColorIndex,
    /// Intensity and alpha.
    IntensityAlpha,
    /// Intensity.
    Intensity,
}

/// The size of a pixel of an image (`G_IM_SIZ_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelSize {
    /// 4 bits.
    Bits4,
    /// 8 bits.
    Bits8,
    /// 16 bits.
    Bits16,
    /// 32 bits.
    Bits32,
}

/// A set of the RSP's geometry-mode flags.
///
/// The flag values are those of F3DEX2 (`gbi.h`, `G_ZBUFFER` and the
/// like), because the game keeps and compares the set as that word
/// (`D_8012D5E0`, the argument of `func_800E7FF8`). The geometry-mode
/// command carries the low 24 bits.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GeometryMode(u32);

impl GeometryMode {
    /// No flag.
    pub const NONE: GeometryMode = GeometryMode(0);
    /// Depth test and depth write (`G_ZBUFFER`).
    pub const Z_BUFFER: GeometryMode = GeometryMode(0x0000_0001);
    /// Vertex colours are interpolated (`G_SHADE`).
    pub const SHADE: GeometryMode = GeometryMode(0x0000_0004);
    /// Triangles that face the viewer are dropped (`G_CULL_FRONT`).
    pub const CULL_FRONT: GeometryMode = GeometryMode(0x0000_0200);
    /// Triangles that face away from the viewer are dropped
    /// (`G_CULL_BACK`).
    pub const CULL_BACK: GeometryMode = GeometryMode(0x0000_0400);
    /// Fog from the vertex depth (`G_FOG`).
    pub const FOG: GeometryMode = GeometryMode(0x0001_0000);
    /// Vertex colours come from the lights (`G_LIGHTING`).
    pub const LIGHTING: GeometryMode = GeometryMode(0x0002_0000);
    /// Texture coordinates come from the normals (`G_TEXTURE_GEN`).
    pub const TEXTURE_GEN: GeometryMode = GeometryMode(0x0004_0000);
    /// Linear texture-coordinate generation (`G_TEXTURE_GEN_LINEAR`).
    pub const TEXTURE_GEN_LINEAR: GeometryMode = GeometryMode(0x0008_0000);
    /// Level-of-detail texture selection by distance (`G_LOD`).
    pub const LOD: GeometryMode = GeometryMode(0x0010_0000);
    /// Smooth instead of flat shading (`G_SHADING_SMOOTH`).
    pub const SHADING_SMOOTH: GeometryMode = GeometryMode(0x0020_0000);

    /// The set a word of the game holds.
    pub const fn from_bits(bits: u32) -> GeometryMode {
        GeometryMode(bits)
    }

    /// The set as the word the game holds.
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// The flags of both sets.
    pub const fn union(self, other: GeometryMode) -> GeometryMode {
        GeometryMode(self.0 | other.0)
    }

    /// Whether every flag of `other` is in this set.
    pub const fn contains(self, other: GeometryMode) -> bool {
        self.0 & other.0 == other.0
    }
}

/// A screen coordinate of the RDP's scissor and rectangle commands: quarter
/// pixels in 12 bits (unsigned 10.2 fixed point), so 0 to 1023.75 pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScreenCoord(u16);

impl ScreenCoord {
    /// The largest value in quarter pixels.
    pub const MAX_QUARTERS: u16 = 0x0FFF;
    /// Whole pixels wrap at this many (10 bits).
    const WHOLE_PIXELS: i32 = 0x400;

    /// The coordinate of this many quarter pixels.
    ///
    /// # Panics
    ///
    /// If `quarters` does not fit into 12 bits.
    pub const fn from_quarters(quarters: u16) -> ScreenCoord {
        assert!(
            quarters <= ScreenCoord::MAX_QUARTERS,
            "a screen coordinate has 12 bits"
        );
        ScreenCoord(quarters)
    }

    /// The coordinate `gDPSetScissor` makes of a pixel position: the
    /// position times 4 as a float, truncated to an integer, of which the
    /// command keeps the low 12 bits. A position outside the screen wraps.
    ///
    /// # Panics
    ///
    /// Where the console stops the game in the conversion: if four times
    /// the position does not fit an `i32` (R-4.5b).
    pub fn from_pixels(pixels: f32) -> ScreenCoord {
        let quarters = truncate_to_i32(pixels * 4.0);
        ScreenCoord((quarters & i32::from(ScreenCoord::MAX_QUARTERS)) as u16)
    }

    /// The coordinate `gDPFillRectangle` makes of a whole pixel position:
    /// the command keeps the low 10 bits of the position and has no
    /// fraction. A position outside the screen wraps.
    pub const fn from_whole_pixels(pixels: i32) -> ScreenCoord {
        ScreenCoord(((pixels & (ScreenCoord::WHOLE_PIXELS - 1)) as u16) << 2)
    }

    /// The coordinate in quarter pixels, 0 to 4095.
    pub const fn quarters(self) -> u16 {
        self.0
    }

    /// The coordinate a command makes of a number of quarter pixels that
    /// may not fit: the texture rectangle keeps the low 12 bits.
    pub const fn from_quarters_wrapping(quarters: i32) -> ScreenCoord {
        ScreenCoord((quarters & ScreenCoord::MAX_QUARTERS as i32) as u16)
    }

    /// The coordinate a texture rectangle makes of a whole pixel position:
    /// the position times 4, wrapping in 32 bits, of which the command keeps
    /// the low 12 bits ([`ScreenCoord::from_quarters_wrapping`]).
    pub const fn from_pixels_wrapping(pixels: i32) -> ScreenCoord {
        ScreenCoord::from_quarters_wrapping(pixels.wrapping_mul(4))
    }
}

/// One of the RDP's eight tile descriptors (`G_TX_RENDERTILE`,
/// `G_TX_LOADTILE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileIndex(u8);

impl TileIndex {
    /// The number of tiles.
    pub const COUNT: u8 = 8;
    /// The tile that primitives are drawn with (`G_TX_RENDERTILE`).
    pub const RENDER: TileIndex = TileIndex(0);
    /// The tile that textures are loaded through (`G_TX_LOADTILE`).
    pub const LOAD: TileIndex = TileIndex(7);

    /// The tile with this number.
    ///
    /// # Panics
    ///
    /// If `number` is 8 or more.
    pub const fn new(number: u8) -> TileIndex {
        assert!(number < TileIndex::COUNT, "the RDP has 8 tiles");
        TileIndex(number)
    }

    /// The tile's number, 0 to 7.
    pub const fn number(self) -> u8 {
        self.0
    }
}

/// A coordinate in a texture image for the tile commands: quarter texels
/// in 12 bits (unsigned 10.2 fixed point).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TexelCoord(u16);

impl TexelCoord {
    /// The largest value in quarter texels.
    pub const MAX_QUARTERS: u16 = 0x0FFF;

    /// The coordinate of a whole texel, as the texture macros of `gbi.h`
    /// make it (`texel << G_TEXTURE_IMAGE_FRAC`); the command keeps the low
    /// 12 bits, so a texel past 1023 wraps.
    pub const fn from_texels(texel: i32) -> TexelCoord {
        TexelCoord(((texel << 2) & TexelCoord::MAX_QUARTERS as i32) as u16)
    }

    /// The coordinate of `quarters` quarter texels, as the commands of
    /// `gbi.h` take them when the caller has already shifted: the command
    /// keeps the low 12 bits.
    pub const fn from_quarters_wrapping(quarters: i32) -> TexelCoord {
        TexelCoord((quarters & TexelCoord::MAX_QUARTERS as i32) as u16)
    }

    /// The coordinate in quarter texels, 0 to 4095.
    pub const fn quarters(self) -> u16 {
        self.0
    }
}

/// How a tile treats one texture coordinate (`G_TX_MIRROR`, `G_TX_CLAMP`,
/// the mask and the shift of `gDPSetTile`).
///
/// The mask and the shift are 4-bit fields of the command, which keeps
/// their low 4 bits as `gDPSetTile` does: a larger value is not an error
/// but wraps. [`TileWrap::new`] keeps them in range.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TileWrap {
    /// Every second repetition is mirrored (`G_TX_MIRROR`; without it
    /// `G_TX_NOMIRROR`).
    pub mirror: bool,
    /// The coordinate is clamped to the tile's rectangle (`G_TX_CLAMP`;
    /// without it `G_TX_WRAP`).
    pub clamp: bool,
    /// The number of bits of the coordinate that repeat, 0 to 15; 0 is no
    /// repetition (`G_TX_NOMASK`).
    pub mask: u8,
    /// The shift of the coordinate for levels of detail, 0 to 15; 0 is none
    /// (`G_TX_NOLOD`).
    pub shift: u8,
}

impl TileWrap {
    /// A wrap with the low 4 bits of `mask` and `shift`, as the command
    /// keeps them.
    pub const fn new(mirror: bool, clamp: bool, mask: u8, shift: u8) -> TileWrap {
        TileWrap {
            mirror,
            clamp,
            mask: mask & 0xF,
            shift: shift & 0xF,
        }
    }

    /// A clamped coordinate without mirroring, mask or shift
    /// (`G_TX_NOMIRROR | G_TX_CLAMP`, `G_TX_NOMASK`, `G_TX_NOLOD`).
    pub const CLAMP: TileWrap = TileWrap {
        mirror: false,
        clamp: true,
        mask: 0,
        shift: 0,
    };
}

/// A pixel of a 16-bit colour image: five bits of red, green and blue and
/// one bit of alpha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba5551 {
    red: u8,
    green: u8,
    blue: u8,
    /// The alpha bit.
    pub opaque: bool,
}

impl Rgba5551 {
    /// The largest value of a channel.
    pub const MAX_CHANNEL: u8 = 31;

    /// The pixel with these five-bit channels.
    ///
    /// # Panics
    ///
    /// If a channel is above 31.
    pub const fn new(red: u8, green: u8, blue: u8, opaque: bool) -> Rgba5551 {
        assert!(
            red <= Rgba5551::MAX_CHANNEL
                && green <= Rgba5551::MAX_CHANNEL
                && blue <= Rgba5551::MAX_CHANNEL,
            "a channel of a 16-bit pixel has 5 bits"
        );
        Rgba5551 {
            red,
            green,
            blue,
            opaque,
        }
    }

    /// The pixel of an eight-bit colour: the top five bits of each channel,
    /// as `GPACK_RGBA5551` keeps them.
    pub const fn from_rgb8(color: Rgb8, opaque: bool) -> Rgba5551 {
        Rgba5551 {
            red: color.r >> 3,
            green: color.g >> 3,
            blue: color.b >> 3,
            opaque,
        }
    }

    /// Red, 0 to 31.
    pub const fn red(self) -> u8 {
        self.red
    }

    /// Green, 0 to 31.
    pub const fn green(self) -> u8 {
        self.green
    }

    /// Blue, 0 to 31.
    pub const fn blue(self) -> u8 {
        self.blue
    }
}

/// A pixel of the depth image: 14 bits of depth (a float of 3 bits
/// exponent and 11 bits mantissa) and 2 bits of depth slope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepthPixel {
    depth: u16,
    slope: u8,
}

impl DepthPixel {
    /// The largest depth (`G_MAXFBZ`).
    pub const MAX_DEPTH: u16 = 0x3FFF;
    /// The largest depth slope.
    pub const MAX_SLOPE: u8 = 3;

    /// The pixel of a cleared depth image: the farthest depth, no slope.
    pub const FARTHEST: DepthPixel = DepthPixel::new(DepthPixel::MAX_DEPTH, 0);

    /// The pixel with this depth and slope.
    ///
    /// # Panics
    ///
    /// If the depth has more than 14 bits or the slope more than 2.
    pub const fn new(depth: u16, slope: u8) -> DepthPixel {
        assert!(
            depth <= DepthPixel::MAX_DEPTH && slope <= DepthPixel::MAX_SLOPE,
            "a depth pixel has 14 bits of depth and 2 of slope"
        );
        DepthPixel { depth, slope }
    }

    /// The depth, 0 to `0x3FFF`.
    pub const fn depth(self) -> u16 {
        self.depth
    }

    /// The depth slope, 0 to 3.
    pub const fn slope(self) -> u8 {
        self.slope
    }
}

/// What a fill rectangle writes into a 16-bit image. The RDP's fill colour
/// is a word of two such pixels; the game always sets both to the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FillColor {
    /// A colour, for a colour image.
    Color(Rgba5551),
    /// A depth, for the depth image bound as the colour image.
    Depth(DepthPixel),
}

/// Where the blender takes a colour from (`G_BL_CLR_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendColor {
    /// The pixel that comes in: the combiner's output, or in the second
    /// cycle the first cycle's result (`G_BL_CLR_IN`).
    Input,
    /// The pixel in the colour image (`G_BL_CLR_MEM`).
    Memory,
    /// The blend colour register (`G_BL_CLR_BL`).
    Blend,
    /// The fog colour register (`G_BL_CLR_FOG`).
    Fog,
}

/// The factor of the blender's first colour (`G_BL_A_*`, `G_BL_0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendAlpha {
    /// The incoming pixel's alpha (`G_BL_A_IN`).
    Input,
    /// The fog alpha (`G_BL_A_FOG`).
    Fog,
    /// The shade alpha (`G_BL_A_SHADE`).
    Shade,
    /// Zero (`G_BL_0`).
    Zero,
}

/// The factor of the blender's second colour (`G_BL_1MA`, `G_BL_A_MEM`,
/// `G_BL_1`, `G_BL_0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendWeight {
    /// One minus the first factor (`G_BL_1MA`).
    OneMinusAlpha,
    /// The alpha (coverage) of the pixel in the colour image
    /// (`G_BL_A_MEM`).
    Memory,
    /// One (`G_BL_1`).
    One,
    /// Zero (`G_BL_0`).
    Zero,
}

/// The blender's set-up for one cycle: it computes
/// `(first * first_factor + second * second_factor) / (first_factor + second_factor)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Blend {
    /// The first colour.
    pub first: BlendColor,
    /// The first colour's factor.
    pub first_factor: BlendAlpha,
    /// The second colour.
    pub second: BlendColor,
    /// The second colour's factor.
    pub second_factor: BlendWeight,
}

impl Blend {
    /// The incoming pixel over the pixel in memory, by the incoming alpha:
    /// the blend of translucent surfaces (the blender part of
    /// `G_RM_XLU_SURF`).
    pub const ALPHA_OVER_MEMORY: Blend = Blend {
        first: BlendColor::Input,
        first_factor: BlendAlpha::Input,
        second: BlendColor::Memory,
        second_factor: BlendWeight::OneMinusAlpha,
    };

    /// The incoming pixel unchanged, for the first cycle of a two-cycle
    /// mode whose second cycle blends (`G_RM_PASS`).
    pub const PASS: Blend = Blend {
        first: BlendColor::Input,
        first_factor: BlendAlpha::Zero,
        second: BlendColor::Input,
        second_factor: BlendWeight::One,
    };
}

/// What happens to the coverage of a pixel that is written (`CVG_DST_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoverageMode {
    /// Old and new coverage are added and clamped (`CVG_DST_CLAMP`).
    Clamp,
    /// Old and new coverage are added and wrap (`CVG_DST_WRAP`).
    Wrap,
    /// Full coverage (`CVG_DST_FULL`).
    Full,
    /// The coverage in memory stays (`CVG_DST_SAVE`).
    Save,
}

/// How a pixel's depth is compared with the depth image (`ZMODE_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepthMode {
    /// Opaque surfaces (`ZMODE_OPA`).
    Opaque,
    /// Interpenetrating surfaces (`ZMODE_INTER`).
    Interpenetrating,
    /// Translucent surfaces (`ZMODE_XLU`).
    Translucent,
    /// Decals (`ZMODE_DEC`).
    Decal,
}

/// The render mode: the RDP's blender set-up of both cycles and the flags
/// that go with it (the argument pair of `gDPSetRenderMode`, whose two
/// halves the macro joins into one field).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderMode {
    /// Edges are antialiased (`AA_EN`).
    pub antialias: bool,
    /// Pixels are tested against the depth image (`Z_CMP`).
    pub depth_compare: bool,
    /// Pixels update the depth image (`Z_UPD`).
    pub depth_update: bool,
    /// The colour image is read, for blending with it (`IM_RD`).
    pub image_read: bool,
    /// Colour is written only where coverage overflows (`CLR_ON_CVG`).
    pub color_on_coverage: bool,
    /// What happens to the coverage in memory.
    pub coverage: CoverageMode,
    /// How depths are compared.
    pub depth_mode: DepthMode,
    /// Coverage is multiplied by alpha (`CVG_X_ALPHA`).
    pub coverage_times_alpha: bool,
    /// Coverage is used as alpha (`ALPHA_CVG_SEL`).
    pub alpha_from_coverage: bool,
    /// The blender runs on every pixel, not only on edges (`FORCE_BL`).
    pub force_blend: bool,
    /// The blender of the first cycle.
    pub first_cycle: Blend,
    /// The blender of the second cycle.
    pub second_cycle: Blend,
}

impl RenderMode {
    /// Translucent surfaces without depth test: `G_RM_XLU_SURF` in the
    /// first cycle and `G_RM_XLU_SURF2` in the second.
    pub const TRANSLUCENT_SURFACE: RenderMode = RenderMode {
        antialias: false,
        depth_compare: false,
        depth_update: false,
        image_read: true,
        color_on_coverage: false,
        coverage: CoverageMode::Full,
        depth_mode: DepthMode::Opaque,
        coverage_times_alpha: false,
        alpha_from_coverage: false,
        force_blend: true,
        first_cycle: Blend::ALPHA_OVER_MEMORY,
        second_cycle: Blend::ALPHA_OVER_MEMORY,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_mode_is_a_set() {
        let both = GeometryMode::CULL_FRONT.union(GeometryMode::CULL_BACK);
        assert_eq!(both.bits(), 0x600);
        assert!(both.contains(GeometryMode::CULL_BACK));
        assert!(!GeometryMode::CULL_BACK.contains(both));
        assert!(both.contains(GeometryMode::NONE));
        assert_eq!(GeometryMode::from_bits(0x400), GeometryMode::CULL_BACK);
        assert_eq!(GeometryMode::default(), GeometryMode::NONE);
    }

    #[test]
    fn scissor_coordinates_are_quarter_pixels_of_the_truncated_float() {
        assert_eq!(ScreenCoord::from_pixels(0.0).quarters(), 0);
        assert_eq!(ScreenCoord::from_pixels(304.0).quarters(), 1216);
        assert_eq!(ScreenCoord::from_pixels(1023.75).quarters(), 4095);
        // The command keeps 12 bits: 1024 pixels wrap to 0, -1 to 1023.
        assert_eq!(ScreenCoord::from_pixels(1024.0).quarters(), 0);
        assert_eq!(ScreenCoord::from_pixels(-1.0).quarters(), 4092);
        // Truncation towards zero, as the C cast.
        assert_eq!(ScreenCoord::from_pixels(0.3).quarters(), 1);
        assert_eq!(ScreenCoord::from_pixels(-0.2).quarters(), 0);
        // The last position whose quarters fit an i32, as a float.
        assert_eq!(ScreenCoord::from_pixels(536_870_880.0).quarters(), 0xF80);
        assert_eq!(ScreenCoord::from_pixels(-536_870_912.0).quarters(), 0);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn a_scissor_coordinate_past_the_i32_range_stops() {
        let _ = ScreenCoord::from_pixels(536_870_912.0);
    }

    #[test]
    fn rectangle_coordinates_are_whole_pixels_of_10_bits() {
        assert_eq!(ScreenCoord::from_whole_pixels(0).quarters(), 0);
        assert_eq!(ScreenCoord::from_whole_pixels(303).quarters(), 1212);
        assert_eq!(ScreenCoord::from_whole_pixels(1023).quarters(), 4092);
        assert_eq!(ScreenCoord::from_whole_pixels(1024).quarters(), 0);
        assert_eq!(ScreenCoord::from_whole_pixels(-1).quarters(), 4092);
        assert_eq!(ScreenCoord::from_whole_pixels(i32::MAX).quarters(), 4092);
        assert_eq!(ScreenCoord::from_whole_pixels(i32::MIN).quarters(), 0);
        assert_eq!(ScreenCoord::from_quarters(4095).quarters(), 4095);
    }

    #[test]
    #[should_panic(expected = "12 bits")]
    fn a_coordinate_of_13_bits_is_refused() {
        let _ = ScreenCoord::from_quarters(0x1000);
    }

    #[test]
    fn a_16_bit_pixel_keeps_the_top_five_bits_of_each_channel() {
        let pixel = Rgba5551::from_rgb8(Rgb8::new(0xFF, 0x87, 0x07), true);
        assert_eq!((pixel.red(), pixel.green(), pixel.blue()), (31, 16, 0));
        assert!(pixel.opaque);
        assert_eq!(Rgba5551::new(31, 0, 1, false).blue(), 1);
    }

    #[test]
    #[should_panic(expected = "5 bits")]
    fn a_channel_of_six_bits_is_refused() {
        let _ = Rgba5551::new(0, 32, 0, true);
    }

    #[test]
    fn the_farthest_depth_is_the_largest() {
        assert_eq!(DepthPixel::FARTHEST.depth(), 0x3FFF);
        assert_eq!(DepthPixel::FARTHEST.slope(), 0);
        assert_eq!(DepthPixel::new(1, 3).slope(), 3);
    }

    #[test]
    #[should_panic(expected = "14 bits")]
    fn a_depth_of_15_bits_is_refused() {
        let _ = DepthPixel::new(0x4000, 0);
    }
}
