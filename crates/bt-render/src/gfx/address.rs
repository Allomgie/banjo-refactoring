//! What a display-list command points to.
//!
//! The original writes an address into the second word of a command: a
//! `KSEG0` pointer turned into a physical address, or a segmented address.
//! The port never sees an address. A command holds an [`Address`], which
//! says *what* the data is: a buffer of the frame, data of the build by
//! name, an image of the platform, or a place in an RSP segment.
//!
//! Later units add what they point to in the same way: a new
//! [`StaticData`] name for a list or table of the build, a new
//! [`FrameBuffer`] for a per-frame arena, or a new variant of [`Address`]
//! for a new kind of data (an asset's vertices, for example), together with
//! its arm in the adapter helper of the oracle tests
//! (`port_tests::display_list`).

use super::modes::LookAtAxis;
use super::viewport::ViewportSlot;

/// The data a command refers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Address {
    /// A place in one of the buffers the game fills every frame.
    Frame {
        /// Which buffer.
        buffer: FrameBuffer,
        /// The offset from the buffer's start in bytes of the original's
        /// layout (8 per command, 64 per matrix, 16 per vertex).
        offset: u32,
    },
    /// Initialised data of the build (ROM content, R-1.10), by name. Its
    /// contents are read from the ROM at run time and never enter the
    /// repository.
    Static(StaticData),
    /// An image of the platform that the RDP draws into or reads.
    Image(ImageHandle),
    /// A place inside an image of the platform: the image and a byte
    /// offset from its start. A command that reads a part of the frame
    /// buffer as a texture points here (the original adds the offset of the
    /// part to the image's address).
    ImageAt {
        /// The image.
        image: ImageHandle,
        /// The offset from the start of the image in bytes. The original
        /// adds it to the image's address, so the sum wraps like the
        /// address.
        offset: u32,
    },
    /// The fixed-point reflection matrix of the planar mirror, a field of
    /// the mirror's state (`D_80128338`, `MirrorState::fixed_reflection`):
    /// the original points into its own state block, which is not initialised
    /// data of the build.
    MirrorMatrix,
    /// An address relative to an RSP segment, as the game's data holds it.
    Segmented(SegmentAddress),
    /// A viewport of the viewport pool (`bt_render::gfx::viewport`), by its
    /// slot: the original points into the pool's array `D_800797B8`, 16
    /// bytes per slot.
    Viewport {
        /// The slot.
        slot: ViewportSlot,
    },
    /// A place inside an asset the cache holds (a sprite's pixels and
    /// display lists, a font's glyph sheet): the original points into the
    /// asset's block in the heap.
    Asset {
        /// The asset.
        asset: AssetId,
        /// The offset from the start of the asset in bytes. The original
        /// adds signed offsets from the asset's header to its address, so
        /// the sum may lie before the asset (it wraps like the address).
        offset: i32,
    },
    /// A place in the data of the model being drawn (its display-list
    /// block): the original points into the model's block in the heap. The
    /// word is the original's pointer, the model-memory address of
    /// `bt_render::model::settings::ModelAddress`; the platform that owns
    /// the model data gives it its meaning.
    ModelData {
        /// The original's pointer word.
        word: u32,
    },
    /// A place at a byte offset into initialised data of the build (a
    /// table of display lists), where [`Address::Static`] names the start
    /// only.
    StaticAt {
        /// The data.
        data: StaticData,
        /// The offset from the data's start in bytes.
        offset: u32,
    },
    /// A light in the ring of reflection look-ats of the model renderer
    /// (`D_8012CA40`, 32 slots of 32 bytes: the light of the x axis, then
    /// the light of the y axis, 16 bytes each). The ring is state of the
    /// renderer, not initialised data of the build.
    LookAtRing {
        /// The slot, 0 to 31.
        slot: u8,
        /// Which of the slot's two lights.
        axis: LookAtAxis,
    },
}

/// The platform's name for a loaded asset, in the original the asset's id
/// in the table of the ROM (`bt_rom::tables`): a command that points into an
/// asset names it, and the platform finds the asset's block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AssetId(pub u32);

/// The buffers the game fills every frame (the three arenas that
/// `func_8001A4B8` of `core1/1E31B40.c` hands out).
///
/// No function of the first unit points into them; the variants are here so
/// that [`Address`] and the adapter helper have their final shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameBuffer {
    /// The display list itself (a branch or a call into the frame's list).
    DisplayList,
    /// The pool of fixed-point matrices.
    Matrices,
    /// The pool of vertices.
    Vertices,
}

/// The static display lists and tables of the build that commands point
/// to. Each is initialised data of the original (ROM content): the port
/// names it, the platform holds its contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticData {
    /// The list the render-state cache calls when a block of cached
    /// drawing begins (`core2/1EC0F10.c`).
    #[doc(alias = "D_80123310")]
    RenderStateBase,
    /// The list that sets up the RSP and RDP state of a frame
    /// (`core2/1EC1380.c`).
    #[doc(alias = "D_80123340")]
    FrameSetup,
    /// The list that turns back-face culling on; the base of the
    /// face-culling segment while back faces are culled
    /// (`core2/1EC1380.c`).
    #[doc(alias = "D_80123418")]
    BackFaceCulling,
    /// The list that turns front-face culling on; the base of the
    /// face-culling segment otherwise (`core2/1EC1380.c`).
    #[doc(alias = "D_80123428")]
    FrontFaceCulling,
    /// The list that puts the RDP into fill mode for the fill-rectangle
    /// helpers (`core2/1E95650.c`).
    #[doc(alias = "D_8011A730")]
    FillRectangleSetup,
    /// The list that sets the RDP up for copying a frame image tile by
    /// tile (`core2/1E99980.c`).
    #[doc(alias = "D_8011A7E0")]
    FrameCopySetup,
    /// The list that ends the copy of a frame image (`core2/1E99980.c`).
    #[doc(alias = "D_8011A840")]
    FrameCopyEnd,
    /// The list that sets the blender for an opaque model draw in render
    /// mode 0 (and 4); the model renderer's mode table
    /// (`core2/1EB5E70.c`, `D_80122DC8`).
    #[doc(alias = "D_8011B9B0")]
    ModelOpaqueModes0,
    /// The list for an opaque model draw in render mode 1.
    #[doc(alias = "D_8011C830")]
    ModelOpaqueModes1,
    /// The list for an opaque model draw in render mode 2.
    #[doc(alias = "D_8011D6B0")]
    ModelOpaqueModes2,
    /// The list for an opaque model draw in render mode 3.
    #[doc(alias = "D_801210B0")]
    ModelOpaqueModes3,
    /// The list for a translucent model draw in render mode 0 (and 4).
    #[doc(alias = "D_8011E530")]
    ModelTranslucentModes0,
    /// The list for a translucent model draw in render mode 1.
    #[doc(alias = "D_8011F3B0")]
    ModelTranslucentModes1,
    /// The list for a translucent model draw in render mode 2.
    #[doc(alias = "D_80120230")]
    ModelTranslucentModes2,
    /// The list for a translucent model draw in render mode 3.
    #[doc(alias = "D_80121F30")]
    ModelTranslucentModes3,
    /// The list that sets the RDP and the RSP up for a batch of sprite
    /// draws (`core2/1EBB4F0.c`).
    #[doc(alias = "D_801231B0")]
    SpriteSetup,
    /// The list that sets the RSP and the RDP up for drawing text
    /// (`core2/1E91790.c`).
    #[doc(alias = "D_8011A630")]
    TextSetup,
    /// The list that puts the RSP and the RDP back after text
    /// (`core2/1E91790.c`).
    #[doc(alias = "D_8011A668")]
    TextEnd,
    /// The strip of the gradient texture that the text printer fills with
    /// rows of increasing intensity (`core2/1E8F430.c`). Unlike the other
    /// names this is a buffer of the build's bss, not initialised data: its
    /// contents are the printer's state (`TextGradient::rows`), not ROM
    /// content.
    #[doc(alias = "D_801281B0")]
    TextGradientStrip,
    /// The list that sets the RSP and RDP up for the falling weather's
    /// particles: the render state before the model of each particle is
    /// called (`core2/1E91790.c`).
    #[doc(alias = "D_8011A690")]
    WeatherParticleSetup,
    /// The three render-mode lists the falling weather's model chooses
    /// from; the base of the segment the model's display list calls
    /// (`core2/1E91790.c`).
    #[doc(alias = "D_8011A6B0")]
    WeatherParticleModes,
    /// The list that sets the RDP up for the blit of the shadow image:
    /// the render mode and the combiner of a translucent black overlay
    /// (`core2/1E7F6A0.c`).
    #[doc(alias = "D_8011A2F8")]
    ShadowBlitSetup,
    /// The list that puts the RDP back after the blit of the shadow image
    /// (`core2/1E7F6A0.c`).
    #[doc(alias = "D_8011A350")]
    ShadowBlitEnd,
    /// The list that sets the RSP and RDP up for a screen-space tint
    /// rectangle (`core2/1E93280.c`).
    #[doc(alias = "D_8011A6E0")]
    TintSetup,
    /// The table of display lists the model renderer's mode node
    /// (`func_800DCEC8`) calls into for a model with geometry flag 2
    /// (`core2/1EB5E70.c`).
    #[doc(alias = "D_80122DF0")]
    ModelModeListsFlag2,
    /// The table of display lists of the mode node for a model with
    /// geometry flag 128.
    #[doc(alias = "D_80122EB0")]
    ModelModeListsFlag128,
    /// The table of display lists of the mode node for a model with
    /// geometry flag 256.
    #[doc(alias = "D_80122F70")]
    ModelModeListsFlag256,
    /// The display list that ends the mode lists of a model: the draw
    /// entry calls it after the model's geometry when the model's geometry
    /// flags chose a table of mode lists (`core2/1EB5E70.c`).
    #[doc(alias = "D_80122DB0")]
    ModelEndModes,
}

/// The platform's name for an image in memory: the frame buffer, the depth
/// buffer or an off-screen colour buffer. The original passes the image's
/// address; the port passes this handle on without looking at it, and the
/// platform gives it its meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageHandle(pub u32);

/// One of the 16 segments of the RSP's segment table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment(u8);

impl Segment {
    /// The number of segments.
    pub const COUNT: u8 = 16;

    /// The segment whose base is the list that sets the current face
    /// culling (the original's `RSP_SEGMENT_FACE_CULLING`).
    pub const FACE_CULLING: Segment = Segment(7);

    /// The segment with this number.
    ///
    /// # Panics
    ///
    /// If `number` is 16 or more: the segment table has 16 entries.
    pub const fn new(number: u8) -> Segment {
        assert!(number < Segment::COUNT, "the RSP has 16 segments");
        Segment(number)
    }

    /// The segment's number, 0 to 15.
    pub const fn number(self) -> u8 {
        self.0
    }
}

/// An address inside a segment: the segment and the offset from its base,
/// which has 24 bits ([`SegmentAddress::new`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentAddress {
    segment: Segment,
    offset: u32,
}

impl SegmentAddress {
    /// The largest offset a segmented address holds.
    pub const MAX_OFFSET: u32 = 0x00FF_FFFF;

    /// The address `offset` bytes into `segment`.
    ///
    /// # Panics
    ///
    /// If `offset` does not fit into 24 bits.
    pub const fn new(segment: Segment, offset: u32) -> SegmentAddress {
        assert!(
            offset <= SegmentAddress::MAX_OFFSET,
            "the offset of a segmented address has 24 bits"
        );
        SegmentAddress { segment, offset }
    }

    /// The start of `segment`.
    pub const fn start_of(segment: Segment) -> SegmentAddress {
        SegmentAddress::new(segment, 0)
    }

    /// The segment.
    pub const fn segment(self) -> Segment {
        self.segment
    }

    /// The offset from the segment's base in bytes, 24 bits.
    pub const fn offset(self) -> u32 {
        self.offset
    }

    /// The address as the word the game's data and commands hold: the
    /// segment number in the top byte, the offset below it.
    pub const fn word(self) -> u32 {
        ((self.segment.number() as u32) << 24) | self.offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_segmented_address_has_its_segment_in_the_top_byte() {
        assert_eq!(
            SegmentAddress::start_of(Segment::FACE_CULLING).word(),
            0x0700_0000
        );
        assert_eq!(
            SegmentAddress::new(Segment::new(15), 0x00FF_FFFF).word(),
            0x0FFF_FFFF
        );
        assert_eq!(SegmentAddress::new(Segment::new(0), 8).word(), 8);
        assert_eq!(Segment::new(3).number(), 3);
    }

    #[test]
    #[should_panic(expected = "16 segments")]
    fn there_is_no_segment_16() {
        let _ = Segment::new(16);
    }

    #[test]
    #[should_panic(expected = "24 bits")]
    fn an_offset_of_25_bits_is_refused() {
        let _ = SegmentAddress::new(Segment::new(1), 0x0100_0000);
    }
}
