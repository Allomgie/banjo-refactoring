//! The colour combiner's inputs (`G_SETCOMBINE`).
//!
//! The RDP's combiner computes `(a - b) * c + d` for the colour and for the
//! alpha of each pixel, once per cycle. Each of the four places takes its
//! own set of inputs, and `gbi.h` gives the same number to different inputs
//! in different places (`G_CCMUX_*` and `G_ACMUX_*`), so each place has its
//! own enum here, with the inputs that place can take. The numbers are in
//! the encoding ([`gbi`](super::gbi)), not here.

/// The combiner's set-up for both cycles. In one-cycle mode the RDP uses
/// the second cycle's set-up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CombineMode {
    /// The first cycle.
    pub first: CombineCycle,
    /// The second cycle.
    pub second: CombineCycle,
}

impl CombineMode {
    /// The same set-up in both cycles.
    pub const fn both(cycle: CombineCycle) -> CombineMode {
        CombineMode {
            first: cycle,
            second: cycle,
        }
    }
}

/// The combiner's set-up for one cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CombineCycle {
    /// The colour equation.
    pub color: ColorCombine,
    /// The alpha equation.
    pub alpha: AlphaCombine,
}

/// The colour equation of one cycle: `(a - b) * c + d`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorCombine {
    /// The minuend.
    pub a: ColorA,
    /// The subtrahend.
    pub b: ColorB,
    /// The factor.
    pub c: ColorC,
    /// The summand.
    pub d: ColorD,
}

/// The alpha equation of one cycle: `(a - b) * c + d`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlphaCombine {
    /// The minuend.
    pub a: AlphaTerm,
    /// The subtrahend.
    pub b: AlphaTerm,
    /// The factor.
    pub c: AlphaFactor,
    /// The summand.
    pub d: AlphaTerm,
}

/// The colour inputs of place `a` (four bits).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorA {
    /// The result of the first cycle (`G_CCMUX_COMBINED`).
    Combined,
    /// The first texture's texel (`G_CCMUX_TEXEL0`).
    Texel0,
    /// The second texture's texel (`G_CCMUX_TEXEL1`).
    Texel1,
    /// The primitive colour (`G_CCMUX_PRIMITIVE`).
    Primitive,
    /// The shade colour of the vertices (`G_CCMUX_SHADE`).
    Shade,
    /// The environment colour (`G_CCMUX_ENVIRONMENT`).
    Environment,
    /// The constant 1 (`G_CCMUX_1`).
    One,
    /// Noise (`G_CCMUX_NOISE`).
    Noise,
    /// The constant 0 (`G_CCMUX_0`).
    Zero,
}

/// The colour inputs of place `b` (four bits).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorB {
    /// The result of the first cycle (`G_CCMUX_COMBINED`).
    Combined,
    /// The first texture's texel (`G_CCMUX_TEXEL0`).
    Texel0,
    /// The second texture's texel (`G_CCMUX_TEXEL1`).
    Texel1,
    /// The primitive colour (`G_CCMUX_PRIMITIVE`).
    Primitive,
    /// The shade colour of the vertices (`G_CCMUX_SHADE`).
    Shade,
    /// The environment colour (`G_CCMUX_ENVIRONMENT`).
    Environment,
    /// The centre of the chroma key (`G_CCMUX_CENTER`).
    KeyCenter,
    /// The colour conversion's constant K4 (`G_CCMUX_K4`).
    ConvertK4,
    /// The constant 0 (`G_CCMUX_0`).
    Zero,
}

/// The colour inputs of place `c` (five bits).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorC {
    /// The result of the first cycle (`G_CCMUX_COMBINED`).
    Combined,
    /// The first texture's texel (`G_CCMUX_TEXEL0`).
    Texel0,
    /// The second texture's texel (`G_CCMUX_TEXEL1`).
    Texel1,
    /// The primitive colour (`G_CCMUX_PRIMITIVE`).
    Primitive,
    /// The shade colour of the vertices (`G_CCMUX_SHADE`).
    Shade,
    /// The environment colour (`G_CCMUX_ENVIRONMENT`).
    Environment,
    /// The scale of the chroma key (`G_CCMUX_SCALE`).
    KeyScale,
    /// The alpha of the first cycle's result (`G_CCMUX_COMBINED_ALPHA`).
    CombinedAlpha,
    /// The first texel's alpha (`G_CCMUX_TEXEL0_ALPHA`).
    Texel0Alpha,
    /// The second texel's alpha (`G_CCMUX_TEXEL1_ALPHA`).
    Texel1Alpha,
    /// The primitive colour's alpha (`G_CCMUX_PRIMITIVE_ALPHA`).
    PrimitiveAlpha,
    /// The shade alpha (`G_CCMUX_SHADE_ALPHA`).
    ShadeAlpha,
    /// The environment colour's alpha (`G_CCMUX_ENV_ALPHA`).
    EnvironmentAlpha,
    /// The level-of-detail fraction (`G_CCMUX_LOD_FRACTION`).
    LodFraction,
    /// The primitive's level-of-detail fraction (`G_CCMUX_PRIM_LOD_FRAC`).
    PrimitiveLodFraction,
    /// The colour conversion's constant K5 (`G_CCMUX_K5`).
    ConvertK5,
    /// The constant 0 (`G_CCMUX_0`).
    Zero,
}

/// The colour inputs of place `d` (three bits).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorD {
    /// The result of the first cycle (`G_CCMUX_COMBINED`).
    Combined,
    /// The first texture's texel (`G_CCMUX_TEXEL0`).
    Texel0,
    /// The second texture's texel (`G_CCMUX_TEXEL1`).
    Texel1,
    /// The primitive colour (`G_CCMUX_PRIMITIVE`).
    Primitive,
    /// The shade colour of the vertices (`G_CCMUX_SHADE`).
    Shade,
    /// The environment colour (`G_CCMUX_ENVIRONMENT`).
    Environment,
    /// The constant 1 (`G_CCMUX_1`).
    One,
    /// The constant 0 (`G_CCMUX_0`).
    Zero,
}

/// The alpha inputs of the places `a`, `b` and `d` (three bits each).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaTerm {
    /// The alpha of the first cycle's result (`G_ACMUX_COMBINED`).
    Combined,
    /// The first texel's alpha (`G_ACMUX_TEXEL0`).
    Texel0,
    /// The second texel's alpha (`G_ACMUX_TEXEL1`).
    Texel1,
    /// The primitive colour's alpha (`G_ACMUX_PRIMITIVE`).
    Primitive,
    /// The shade alpha (`G_ACMUX_SHADE`).
    Shade,
    /// The environment colour's alpha (`G_ACMUX_ENVIRONMENT`).
    Environment,
    /// The constant 1 (`G_ACMUX_1`).
    One,
    /// The constant 0 (`G_ACMUX_0`).
    Zero,
}

/// The alpha inputs of place `c` (three bits).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaFactor {
    /// The level-of-detail fraction (`G_ACMUX_LOD_FRACTION`).
    LodFraction,
    /// The first texel's alpha (`G_ACMUX_TEXEL0`).
    Texel0,
    /// The second texel's alpha (`G_ACMUX_TEXEL1`).
    Texel1,
    /// The primitive colour's alpha (`G_ACMUX_PRIMITIVE`).
    Primitive,
    /// The shade alpha (`G_ACMUX_SHADE`).
    Shade,
    /// The environment colour's alpha (`G_ACMUX_ENVIRONMENT`).
    Environment,
    /// The primitive's level-of-detail fraction (`G_ACMUX_PRIM_LOD_FRAC`).
    PrimitiveLodFraction,
    /// The constant 0 (`G_ACMUX_0`).
    Zero,
}
