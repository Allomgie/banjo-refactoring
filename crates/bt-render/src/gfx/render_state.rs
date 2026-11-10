//! The render-state cache: it remembers the RDP state that a run of 2D
//! drawing last set, and writes a command only when a setting changes.
//!
//! Ported from `core2/1EC0F10.c` (decomp `dd255b2`), all 12 functions. The
//! one caller of the setters is `core2/1E8F430.c`, which draws runs of
//! textured rectangles with them.
//!
//! # What the original does
//!
//! Changing a setting of the RDP costs a command, and before it a pipe
//! sync if primitives are still in the pipeline. The cache keeps the last
//! value of six settings (the combiner as one of three presets, the cycle
//! type with its render mode, the primitive colour, the texture filter,
//! the look-up table mode and the texture perspective). A setter compares
//! the new value with the remembered one and returns at once if they are
//! equal. Otherwise it remembers the value, writes the pipe sync if one is
//! due, and writes the command. The caller says when a sync is due (after
//! it has drawn something); the first setter that then writes a command
//! writes the sync before it, the later ones do not.
//!
//! A block of cached drawing begins with a call of a static list that
//! puts the RDP into a known state, after which the cache forgets what it
//! knew; it ends with the settings that the rest of the frame expects.
//!
//! # Shape of the port
//!
//! The global `D_8012D580` is the owned [`RenderStateCache`]; the
//! functions are its methods and append to the [`DisplayList`] they are
//! given.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800E7620`, `func_800E7A2C` | [`RenderStateCache::reset`] |
//! | `func_800E765C` | [`RenderStateCache::flush_pipe_sync`] |
//! | `func_800E7694` | [`RenderStateCache::request_pipe_sync`] |
//! | `func_800E76A4` | [`RenderStateCache::set_combiner`] |
//! | `func_800E7778` | [`RenderStateCache::set_cycle_type`] |
//! | `func_800E7828` | [`RenderStateCache::set_prim_color`] |
//! | `func_800E78C8` | [`RenderStateCache::set_texture_filter`] |
//! | `func_800E7928` | [`RenderStateCache::set_texture_lut`] |
//! | `func_800E7988` | [`RenderStateCache::set_texture_perspective`] |
//! | `func_800E79E8` | [`RenderStateCache::begin`] |
//! | `func_800E7A4C` | [`RenderStateCache::end`] |
//!
//! | Field of `D_8012D580` | Rust |
//! |---|---|
//! | `prim_color` (+0x00, four words) | [`RenderStateCache::prim_color`] |
//! | `texture_lut` (+0x10) | [`RenderStateCache::texture_lut`] |
//! | `cycle_type` (+0x14) | [`RenderStateCache::cycle_type`] |
//! | `filtering_mode` (+0x18) | [`RenderStateCache::texture_filter`] |
//! | `texture_persp` (+0x1C) | [`RenderStateCache::texture_perspective`] |
//! | `combiner` (+0x20) | [`RenderStateCache::combiner`] |
//! | `needs_pipesync` (+0x24) | [`RenderStateCache::pipe_sync_due`] |
//! | `unk25` (+0x25) | [`RenderStateCache::block_open`] |
//!
//! Nothing is deferred.
//!
//! # Equivalence decisions
//!
//! - **Typed settings.** The original's setters take a word and store it:
//!   the cycle type, the filter, the look-up table mode and the texture
//!   perspective are the values of `gbi.h` at their place in the
//!   other-mode word (`G_CYC_*`, `G_TF_*`, `G_TT_*`, `G_TP_*`), which the
//!   command then carries unchanged, and the combiner is a number 0 to 2.
//!   The port takes the typed values. Every call of the game passes one of
//!   them (`core2/1E8F430.c`: the cycle types 0 and `0x100000`, the
//!   filters 0 and `0x2000`, the tables 0 and `0x8000`, the perspectives 0
//!   and `0x80000`, the combiners 0, 1 and 2). What the original does with
//!   any other word (it stores it and writes it into the command; a
//!   combiner above 2 writes the pipe sync and no command) has no
//!   counterpart, and the oracle test does not run it.
//! - **"Not known" is `None`.** The reset writes `-1` into the combiner,
//!   the cycle type, the filter and the four words of the primitive
//!   colour: a value no setter is called with, so the next call always
//!   writes its command. The port holds `Option`s there. A primitive
//!   colour with some words `-1` and others not cannot arise (the words
//!   are only written together) and has no counterpart either.
//! - **The primitive colour** is compared and kept as the four bytes the
//!   setter receives. The original widens them to four words with
//!   `func_800F2EFC`, compares them with `func_800F371C` and copies them
//!   with `func_800F2E7C` (the colour library of `core2/1ECBCC0.c`, in
//!   `bt_core::math::color`); for bytes that is the comparison and the
//!   copy of the bytes.
//! - **The start value.** The original's cache is zeroed memory until the
//!   first reset. [`RenderStateCache::new`] is that state: all words 0,
//!   which are valid settings (a black transparent colour, one cycle, the
//!   point filter, no table, no perspective, combiner 0).
//! - **`func_800E7A2C`** takes the cursor and does not use it; it is the
//!   reset, with both names.
//! - **`block_open`** (`unk25`) is written by `begin` and `end` and read
//!   by nothing in the game (decomp `dd255b2`); it is kept because it is
//!   state the original has.
//!
//! # Functions without a caller
//!
//! None: `func_800E7620` and `func_800E765C` are called inside the file
//! only.

use bt_core::math::color::Rgba8;

use super::combine::{
    AlphaCombine, AlphaFactor, AlphaTerm, ColorA, ColorB, ColorC, ColorCombine, ColorD,
    CombineCycle,
};
use super::display_list::{
    Address, CombineMode, Command, CycleType, DisplayList, RenderMode, StaticData, TextureFilter,
    TextureLut,
};
use super::modes::{Blend, DepthMode};

/// The three combiner set-ups the cache knows, by the number the original
/// passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Combiner {
    /// 0: the texel times the primitive colour, in colour and alpha.
    TextureTimesPrimitive,
    /// 1: for two-cycle mode. The first cycle takes the first texel's
    /// colour and the product of the two texels' alphas; the second
    /// multiplies both by the primitive colour.
    TwoTexturesTimesPrimitive,
    /// 2: the primitive colour alone, in colour and alpha.
    PrimitiveOnly,
}

impl Combiner {
    /// `(x - 0) * PRIMITIVE + 0` for colour and alpha, with `x` the texel
    /// or the first cycle's result.
    const fn times_primitive(color: ColorA, alpha: AlphaTerm) -> CombineCycle {
        CombineCycle {
            color: ColorCombine {
                a: color,
                b: ColorB::Zero,
                c: ColorC::Primitive,
                d: ColorD::Zero,
            },
            alpha: AlphaCombine {
                a: alpha,
                b: AlphaTerm::Zero,
                c: AlphaFactor::Primitive,
                d: AlphaTerm::Zero,
            },
        }
    }

    /// `(0 - 0) * 0 + TEXEL0` for the colour and
    /// `(TEXEL0 - 0) * TEXEL1 + 0` for the alpha.
    const FIRST_TEXEL_WITH_BOTH_ALPHAS: CombineCycle = CombineCycle {
        color: ColorCombine {
            a: ColorA::Zero,
            b: ColorB::Zero,
            c: ColorC::Zero,
            d: ColorD::Texel0,
        },
        alpha: AlphaCombine {
            a: AlphaTerm::Texel0,
            b: AlphaTerm::Zero,
            c: AlphaFactor::Texel1,
            d: AlphaTerm::Zero,
        },
    };

    /// `(0 - 0) * 0 + PRIMITIVE` for colour and alpha.
    const PRIMITIVE: CombineCycle = CombineCycle {
        color: ColorCombine {
            a: ColorA::Zero,
            b: ColorB::Zero,
            c: ColorC::Zero,
            d: ColorD::Primitive,
        },
        alpha: AlphaCombine {
            a: AlphaTerm::Zero,
            b: AlphaTerm::Zero,
            c: AlphaFactor::Zero,
            d: AlphaTerm::Primitive,
        },
    };

    /// The combiner inputs of this set-up, as the original's three
    /// `gDPSetCombineLERP` give them.
    pub const fn mode(self) -> CombineMode {
        match self {
            Combiner::TextureTimesPrimitive => {
                CombineMode::both(Combiner::times_primitive(ColorA::Texel0, AlphaTerm::Texel0))
            }
            Combiner::TwoTexturesTimesPrimitive => CombineMode {
                first: Combiner::FIRST_TEXEL_WITH_BOTH_ALPHAS,
                second: Combiner::times_primitive(ColorA::Combined, AlphaTerm::Combined),
            },
            Combiner::PrimitiveOnly => CombineMode::both(Combiner::PRIMITIVE),
        }
    }
}

/// The render mode that goes with a cycle type: translucent surfaces with
/// the translucent depth mode. In one-cycle mode both cycles blend
/// (`G_RM_XLU_SURF | ZMODE_XLU`, `G_RM_XLU_SURF2 | ZMODE_XLU`); in every
/// other the first cycle passes its pixel on to the second (`G_RM_PASS`).
const fn render_mode_for(cycle_type: CycleType) -> RenderMode {
    let translucent = RenderMode {
        depth_mode: DepthMode::Translucent,
        ..RenderMode::TRANSLUCENT_SURFACE
    };
    match cycle_type {
        CycleType::OneCycle => translucent,
        CycleType::TwoCycle | CycleType::Copy | CycleType::Fill => RenderMode {
            first_cycle: Blend::PASS,
            ..translucent
        },
    }
}

/// The settings the cache last wrote (catalogue entry `RenderStateCache`,
/// the original's `D_8012D580`).
#[doc(alias = "D_8012D580")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderStateCache {
    /// The primitive colour; `None` after a reset.
    pub prim_color: Option<Rgba8>,
    /// The texture look-up table mode.
    pub texture_lut: TextureLut,
    /// The cycle type; `None` after a reset.
    pub cycle_type: Option<CycleType>,
    /// The texture filter; `None` after a reset.
    pub texture_filter: Option<TextureFilter>,
    /// Whether texture coordinates are perspective-corrected.
    pub texture_perspective: bool,
    /// The combiner set-up; `None` after a reset.
    pub combiner: Option<Combiner>,
    /// A pipe sync is due before the next command the cache writes.
    pub pipe_sync_due: bool,
    /// A block of cached drawing is open: set by [`begin`](Self::begin),
    /// cleared by [`end`](Self::end), read by nothing.
    pub block_open: bool,
}

impl RenderStateCache {
    /// The cache as the original has it before the first reset: zeroed
    /// memory.
    pub const fn new() -> RenderStateCache {
        RenderStateCache {
            prim_color: Some(Rgba8::new(0, 0, 0, 0)),
            texture_lut: TextureLut::None,
            cycle_type: Some(CycleType::OneCycle),
            texture_filter: Some(TextureFilter::Point),
            texture_perspective: false,
            combiner: Some(Combiner::TextureTimesPrimitive),
            pipe_sync_due: false,
            block_open: false,
        }
    }

    /// Forgets the colour, the cycle type, the combiner and the filter, so
    /// that the next setter of each writes its command; takes the look-up
    /// table to be off and the texture perspective to be on, and no pipe
    /// sync to be due. `block_open` stays.
    #[doc(alias = "func_800E7620")]
    #[doc(alias = "func_800E7A2C")]
    pub fn reset(&mut self) {
        self.prim_color = None;
        self.cycle_type = None;
        self.combiner = None;
        self.texture_filter = None;
        self.texture_lut = TextureLut::None;
        self.texture_perspective = true;
        self.pipe_sync_due = false;
    }

    /// Writes the pipe sync if one is due.
    #[doc(alias = "func_800E765C")]
    pub fn flush_pipe_sync(&mut self, list: &mut DisplayList) {
        if self.pipe_sync_due {
            list.push(Command::PipeSync);
            self.pipe_sync_due = false;
        }
    }

    /// Notes that a pipe sync is due before the next change of a setting:
    /// the caller has drawn something.
    #[doc(alias = "func_800E7694")]
    pub fn request_pipe_sync(&mut self) {
        self.pipe_sync_due = true;
    }

    /// Selects a combiner set-up, if it is not the current one.
    #[doc(alias = "func_800E76A4")]
    pub fn set_combiner(&mut self, list: &mut DisplayList, combiner: Combiner) {
        if self.combiner != Some(combiner) {
            self.combiner = Some(combiner);
            self.flush_pipe_sync(list);
            list.push(Command::SetCombine(combiner.mode()));
        }
    }

    /// Sets the cycle type and the render mode that goes with it, if the
    /// cycle type is not the current one.
    #[doc(alias = "func_800E7778")]
    pub fn set_cycle_type(&mut self, list: &mut DisplayList, cycle_type: CycleType) {
        if self.cycle_type != Some(cycle_type) {
            self.cycle_type = Some(cycle_type);
            self.flush_pipe_sync(list);
            list.push(Command::SetCycleType(cycle_type));
            list.push(Command::SetRenderMode(render_mode_for(cycle_type)));
        }
    }

    /// Sets the primitive colour, if it is not the current one. The two
    /// level-of-detail fields of the command are 0.
    #[doc(alias = "func_800E7828")]
    pub fn set_prim_color(&mut self, list: &mut DisplayList, color: Rgba8) {
        if self.prim_color != Some(color) {
            self.prim_color = Some(color);
            self.flush_pipe_sync(list);
            list.push(Command::SetPrimColor {
                min_level: 0,
                lod_fraction: 0,
                color,
            });
        }
    }

    /// Sets the texture filter, if it is not the current one.
    #[doc(alias = "func_800E78C8")]
    pub fn set_texture_filter(&mut self, list: &mut DisplayList, filter: TextureFilter) {
        if self.texture_filter != Some(filter) {
            self.texture_filter = Some(filter);
            self.flush_pipe_sync(list);
            list.push(Command::SetTextureFilter(filter));
        }
    }

    /// Sets the texture look-up table mode, if it is not the current one.
    #[doc(alias = "func_800E7928")]
    pub fn set_texture_lut(&mut self, list: &mut DisplayList, lut: TextureLut) {
        if self.texture_lut != lut {
            self.texture_lut = lut;
            self.flush_pipe_sync(list);
            list.push(Command::SetTextureLut(lut));
        }
    }

    /// Turns the perspective correction of texture coordinates on or off,
    /// if it is not so already.
    #[doc(alias = "func_800E7988")]
    pub fn set_texture_perspective(&mut self, list: &mut DisplayList, on: bool) {
        if self.texture_perspective != on {
            self.texture_perspective = on;
            self.flush_pipe_sync(list);
            list.push(Command::SetTexturePerspective(on));
        }
    }

    /// Begins a block of cached drawing: calls the static list that sets
    /// the RDP's base state, and resets the cache.
    #[doc(alias = "func_800E79E8")]
    pub fn begin(&mut self, list: &mut DisplayList) {
        list.push(Command::CallList(Address::Static(
            StaticData::RenderStateBase,
        )));
        self.reset();
        self.block_open = true;
    }

    /// Ends a block of cached drawing: no look-up table, texture
    /// perspective on, the bilinear filter, each written only if it is not
    /// the current setting.
    #[doc(alias = "func_800E7A4C")]
    pub fn end(&mut self, list: &mut DisplayList) {
        self.set_texture_lut(list, TextureLut::None);
        self.set_texture_perspective(list, true);
        self.set_texture_filter(list, TextureFilter::Bilerp);
        self.block_open = false;
    }
}

impl Default for RenderStateCache {
    fn default() -> RenderStateCache {
        RenderStateCache::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::gbi::{Operand, encode};

    fn words(list: &DisplayList) -> Vec<(u32, u32)> {
        list.commands()
            .iter()
            .map(|command| {
                let encoded = encode(command);
                match encoded.w1 {
                    Operand::Data(w1) => (encoded.w0, w1),
                    Operand::Address(address) => panic!("{command:?} points to {address:?}"),
                }
            })
            .collect()
    }

    #[test]
    fn a_setter_writes_once() {
        let mut cache = RenderStateCache::new();
        let mut list = DisplayList::new();
        cache.reset();
        cache.set_texture_filter(&mut list, TextureFilter::Bilerp);
        cache.set_texture_filter(&mut list, TextureFilter::Bilerp);
        assert_eq!(
            list.commands(),
            [Command::SetTextureFilter(TextureFilter::Bilerp)]
        );
        // The reset takes the table to be off and the perspective on.
        cache.set_texture_lut(&mut list, TextureLut::None);
        cache.set_texture_perspective(&mut list, true);
        assert_eq!(list.len(), 1);
    }

    #[test]
    fn the_pipe_sync_goes_before_the_first_change_only() {
        let mut cache = RenderStateCache::new();
        let mut list = DisplayList::new();
        cache.reset();
        cache.request_pipe_sync();
        cache.set_texture_lut(&mut list, TextureLut::None);
        assert!(list.is_empty() && cache.pipe_sync_due);
        cache.set_texture_lut(&mut list, TextureLut::Rgba16);
        cache.set_texture_perspective(&mut list, false);
        assert_eq!(
            list.commands(),
            [
                Command::PipeSync,
                Command::SetTextureLut(TextureLut::Rgba16),
                Command::SetTexturePerspective(false),
            ]
        );
        assert!(!cache.pipe_sync_due);
    }

    #[test]
    fn the_cycle_type_brings_its_render_mode() {
        let mut cache = RenderStateCache::new();
        let mut list = DisplayList::new();
        cache.reset();
        cache.set_cycle_type(&mut list, CycleType::OneCycle);
        cache.set_cycle_type(&mut list, CycleType::TwoCycle);
        // G_RM_XLU_SURF | ZMODE_XLU | G_RM_XLU_SURF2, then with G_RM_PASS
        // in the first cycle.
        assert_eq!(
            words(&list),
            [
                (0xE300_0A01, 0),
                (0xE200_001C, 0x0050_4A40),
                (0xE300_0A01, 0x0010_0000),
                (0xE200_001C, 0x0C18_4A40),
            ]
        );
    }

    #[test]
    fn the_combiners_are_the_three_of_the_original() {
        let mut cache = RenderStateCache::new();
        let mut list = DisplayList::new();
        cache.reset();
        cache.set_combiner(&mut list, Combiner::TextureTimesPrimitive);
        cache.set_combiner(&mut list, Combiner::TwoTexturesTimesPrimitive);
        cache.set_combiner(&mut list, Combiner::PrimitiveOnly);
        cache.set_combiner(&mut list, Combiner::PrimitiveOnly);
        // gDPSetCombineLERP of gbi.h with the original's three argument
        // lists, worked out by hand.
        assert_eq!(
            words(&list),
            [
                (0xFC11_9623, 0xFF2F_FFFF),
                (0xFCFF_9403, 0xFF0C_FFFF),
                (0xFCFF_FFFF, 0xFFFD_F6FB),
            ]
        );
    }

    #[test]
    fn a_block_begins_with_the_base_list_and_ends_with_the_defaults() {
        let mut cache = RenderStateCache::new();
        let mut list = DisplayList::new();
        cache.request_pipe_sync();
        cache.begin(&mut list);
        assert!(cache.block_open && !cache.pipe_sync_due);
        assert_eq!(cache.prim_color, None);
        cache.set_prim_color(&mut list, Rgba8::new(1, 2, 3, 4));
        cache.set_prim_color(&mut list, Rgba8::new(1, 2, 3, 4));
        cache.set_texture_lut(&mut list, TextureLut::Rgba16);
        cache.end(&mut list);
        assert!(!cache.block_open);
        assert_eq!(
            list.commands(),
            [
                Command::CallList(Address::Static(StaticData::RenderStateBase)),
                Command::SetPrimColor {
                    min_level: 0,
                    lod_fraction: 0,
                    color: Rgba8::new(1, 2, 3, 4),
                },
                Command::SetTextureLut(TextureLut::Rgba16),
                Command::SetTextureLut(TextureLut::None),
                Command::SetTextureFilter(TextureFilter::Bilerp),
            ]
        );
    }

    #[test]
    fn the_start_state_is_zeroed_memory() {
        let mut cache = RenderStateCache::default();
        let mut list = DisplayList::new();
        cache.set_prim_color(&mut list, Rgba8::new(0, 0, 0, 0));
        cache.set_cycle_type(&mut list, CycleType::OneCycle);
        cache.set_texture_filter(&mut list, TextureFilter::Point);
        cache.set_texture_lut(&mut list, TextureLut::None);
        cache.set_texture_perspective(&mut list, false);
        cache.set_combiner(&mut list, Combiner::TextureTimesPrimitive);
        assert!(list.is_empty());
    }
}
