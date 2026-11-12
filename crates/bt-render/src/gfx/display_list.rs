//! The display list: the typed commands the game's render code writes for
//! the RSP and the RDP, and the list they are appended to.
//!
//! # What the original does
//!
//! The render code of the original writes F3DEX2 commands of two words
//! each through a cursor (`Gfx **gfx`, in places declared `s32` or
//! `void *`): it builds a command with a macro of libultra's `gbi.h` at
//! `*gfx` and moves the cursor on. The frame's list is handed to the RSP
//! at the end of the frame.
//!
//! # Shape of the port
//!
//! A display list is a [`DisplayList`]: a sequence of [`Command`]s. A
//! function that writes commands takes `&mut DisplayList` and appends
//! ([`DisplayList::push`]); it never sees a buffer, an address or a GBI
//! word. A command is a variant of the enum with typed fields: modes and
//! formats are enums ([`modes`](super::modes), [`combine`](super::combine)), coordinates and colours are
//! small value types, and what a command points to is an [`Address`]
//! ([`address`](super::address)) that names the data instead of holding a pointer.
//!
//! The bit layout of the commands is in one place, [`gbi`](super::gbi): one function
//! per command or family, documented against `gbi.h`. The oracle tests
//! encode the port's list with it and compare it word by word with what
//! the original wrote (docs/VERIFICATION.md §6); in phase 2 the platform's
//! backend interprets the typed commands and needs no encoding
//! (ARCHITECTURE D-13).
//!
//! # Adding a command
//!
//! A later unit that writes a command this enum does not have adds it in
//! the same style (the steps with an example are in
//! docs/PORTING_GUIDE.md, "Display lists"):
//!
//! 1. one variant per command of `gbi.h`, named after what the command
//!    does, or one per family where `gbi.h` builds several macros on one
//!    command and they differ in one field (the other-mode commands are
//!    the model: each has its own variant because each sets another field
//!    with another type);
//! 2. typed fields: an enum for every mode and format, a value type for a
//!    packed number, an [`Address`] for every pointer. A raw word is
//!    allowed only where the original writes a word it does not interpret,
//!    and the variant's doc says so;
//! 3. its encoding in [`gbi::encode`](super::gbi::encode), with a unit test of the bit layout
//!    of every field at its edges.
//!
//! This module has no original function of its own. The functions that
//! write lists are in the sibling modules of [`gfx`](super).

pub use super::address::{
    Address, AssetId, FrameBuffer, ImageHandle, Segment, SegmentAddress, StaticData,
};
pub use super::combine::CombineMode;
pub use super::modes::{
    AlphaCompare, ColorDither, CycleType, FillColor, GeometryMode, ImageFormat, LookAtAxis,
    MatrixOperation, MatrixTarget, PipelineMode, PixelSize, RenderMode, ScissorMode, ScreenCoord,
    TexelCoord, TextureFilter, TextureLod, TextureLut, TileIndex, TileWrap,
};

use bt_core::math::color::Rgba8;

/// One command of a display list.
///
/// The variants are the commands the ported render code writes so far; the
/// macro of `gbi.h` that the original uses for each is named in its doc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Waits until the RDP has finished the primitives in its pipeline,
    /// before a change of its state (`gDPPipeSync`).
    PipeSync,
    /// Waits until the RDP has finished everything and signals the end of
    /// the frame's drawing (`gDPFullSync`).
    FullSync,
    /// Ends the list: the RSP returns to the calling list, or stops
    /// (`gSPEndDisplayList`).
    EndList,
    /// Runs another list and comes back (`gSPDisplayList`).
    CallList(Address),
    /// Sets the base of an RSP segment (`gSPSegment`).
    SetSegment {
        /// The segment.
        segment: Segment,
        /// What the segment starts at.
        base: Address,
    },
    /// Clears and then sets geometry-mode flags (`gSPGeometryMode`;
    /// `gSPSetGeometryMode` clears none, `gSPClearGeometryMode` sets none).
    GeometryMode {
        /// The flags to clear.
        clear: GeometryMode,
        /// The flags to set.
        set: GeometryMode,
    },
    /// Sets the inputs of the colour combiner (`gDPSetCombineLERP`).
    SetCombine(CombineMode),
    /// Sets the cycle type (`gDPSetCycleType`).
    SetCycleType(CycleType),
    /// Sets the texture filter (`gDPSetTextureFilter`).
    SetTextureFilter(TextureFilter),
    /// Sets the texture look-up table mode (`gDPSetTextureLUT`).
    SetTextureLut(TextureLut),
    /// Turns the perspective correction of texture coordinates on or off
    /// (`gDPSetTexturePersp`).
    SetTexturePerspective(bool),
    /// Sets the render mode: the blender and its flags
    /// (`gDPSetRenderMode`).
    SetRenderMode(RenderMode),
    /// Sets the primitive colour (`gDPSetPrimColor`).
    SetPrimColor {
        /// The minimum level of detail, in 1/256.
        min_level: u8,
        /// The primitive's level-of-detail fraction, in 1/256.
        lod_fraction: u8,
        /// The colour.
        color: Rgba8,
    },
    /// Sets the scissor rectangle: nothing is drawn outside it
    /// (`gDPSetScissor`).
    SetScissor {
        /// Which lines the scissor lets through.
        mode: ScissorMode,
        /// The left edge.
        left: ScreenCoord,
        /// The top edge.
        top: ScreenCoord,
        /// The right edge (exclusive).
        right: ScreenCoord,
        /// The bottom edge (exclusive).
        bottom: ScreenCoord,
    },
    /// Sets what fill rectangles write (`gDPSetFillColor`).
    SetFillColor(FillColor),
    /// Draws a rectangle; in fill mode the edges are inclusive
    /// (`gDPFillRectangle`).
    FillRectangle {
        /// The left edge.
        left: ScreenCoord,
        /// The top edge.
        top: ScreenCoord,
        /// The right edge.
        right: ScreenCoord,
        /// The bottom edge.
        bottom: ScreenCoord,
    },
    /// Sets the image the RDP draws into (`gDPSetColorImage`).
    SetColorImage {
        /// The image's format.
        format: ImageFormat,
        /// The size of its pixels.
        size: PixelSize,
        /// Its width in pixels, 1 to 4096; the command holds the width
        /// minus one in 12 bits, so 0 stands for 4096 and larger widths
        /// wrap.
        width: u16,
        /// The image.
        image: Address,
    },
    /// Sets the depth image (`gDPSetDepthImage`).
    SetDepthImage(Address),
    /// Sets the viewport: the scale and translation that turn clip
    /// coordinates into screen coordinates (`gSPViewport`).
    SetViewport(Address),
    /// Sets the image that textures are loaded from
    /// (`gDPSetTextureImage`).
    SetTextureImage {
        /// The image's format.
        format: ImageFormat,
        /// The size of its pixels.
        size: PixelSize,
        /// Its width in pixels; the command holds the width minus one in
        /// 12 bits, as [`Command::SetColorImage`] does.
        width: u16,
        /// The image.
        image: Address,
    },
    /// Describes a tile: where its texels lie in texture memory, their
    /// format, and how coordinates outside it are treated (`gDPSetTile`).
    SetTile {
        /// The format of the texels.
        format: ImageFormat,
        /// The size of a texel.
        size: PixelSize,
        /// The length of a line of the tile in 64-bit words (9 bits).
        line: u16,
        /// Where the tile starts in texture memory, in 64-bit words
        /// (9 bits).
        memory_offset: u16,
        /// The tile that is described.
        tile: TileIndex,
        /// The palette of a 4-bit colour-index tile: a 4-bit field, of
        /// which the command keeps the low 4 bits, as `gDPSetTile` does.
        palette: u8,
        /// The treatment of the t coordinate.
        t: TileWrap,
        /// The treatment of the s coordinate.
        s: TileWrap,
    },
    /// Waits until the RDP has finished the texture load in progress
    /// (`gDPLoadSync`).
    LoadSync,
    /// Loads a rectangle of the texture image into a tile (`gDPLoadTile`).
    LoadTile {
        /// The tile.
        tile: TileIndex,
        /// The left edge.
        left: TexelCoord,
        /// The top edge.
        top: TexelCoord,
        /// The right edge (inclusive).
        right: TexelCoord,
        /// The bottom edge (inclusive).
        bottom: TexelCoord,
    },
    /// Sets the rectangle of the texture that a tile shows
    /// (`gDPSetTileSize`).
    SetTileSize {
        /// The tile.
        tile: TileIndex,
        /// The left edge.
        left: TexelCoord,
        /// The top edge.
        top: TexelCoord,
        /// The right edge (inclusive).
        right: TexelCoord,
        /// The bottom edge (inclusive).
        bottom: TexelCoord,
    },
    /// Draws a rectangle with a tile's texture (`gSPTextureRectangle`,
    /// `gSPScisTextureRectangle`). F3DEX2 writes it as three commands, so
    /// it takes the room of three in a list
    /// ([`Command::slots`]).
    TextureRectangle {
        /// The tile.
        tile: TileIndex,
        /// The left edge.
        left: ScreenCoord,
        /// The top edge.
        top: ScreenCoord,
        /// The right edge.
        right: ScreenCoord,
        /// The bottom edge.
        bottom: ScreenCoord,
        /// The s coordinate at the top left corner, in 1/32 texels.
        s: i16,
        /// The t coordinate at the top left corner, in 1/32 texels.
        t: i16,
        /// The change of s per pixel to the right, in 1/1024 texels.
        ds_dx: i16,
        /// The change of t per pixel downwards, in 1/1024 texels.
        dt_dy: i16,
    },
    /// Puts a fixed-point matrix onto one of the RSP's two matrix stacks
    /// (`gSPMatrix`).
    Matrix {
        /// The matrix.
        matrix: Address,
        /// The stack it goes to.
        target: MatrixTarget,
        /// Whether it replaces the stack's top or is multiplied with it.
        operation: MatrixOperation,
        /// Whether the stack's top is pushed first, so that it can be
        /// popped back.
        push: bool,
    },
    /// Sets the factor the RSP scales `w` with before the perspective
    /// division, so that the division keeps its precision
    /// (`gSPPerspNormalize`).
    PerspectiveNormalize(u16),
    /// Takes `count` matrices off the model-view stack
    /// (`gSPPopMatrix`, `gSPPopMatrixN`).
    PopMatrix {
        /// How many matrices.
        count: u8,
    },
    /// Waits until the RDP has finished the tile descriptors it is using,
    /// before a tile is described again (`gDPTileSync`).
    TileSync,
    /// Loads a run of texels of the texture image into a tile in one go
    /// (`gDPLoadBlock`). The macro takes the last texel as an int, keeps at
    /// most 2047 of it and the low 12 bits of every field;
    /// [`Command::load_block`] does that.
    LoadBlock {
        /// The tile.
        tile: TileIndex,
        /// The first texel's column (12 bits).
        left: u16,
        /// The first texel's row (12 bits).
        top: u16,
        /// The last texel to load, at most 2047 (12 bits).
        last_texel: u16,
        /// The increase of the line counter per 64-bit word, which the RDP
        /// uses to find the line breaks of the texture (12 bits).
        dxt: u16,
    },
    /// Loads a palette into the texture memory from the texture image
    /// (`gDPLoadTLUTCmd`).
    LoadTlut {
        /// The tile whose memory offset says where the palette goes.
        tile: TileIndex,
        /// The number of colours minus one (10 bits).
        count: u16,
    },
    /// Sets the environment colour (`gDPSetEnvColor`).
    SetEnvColor(Rgba8),
    /// Sets the blend colour (`gDPSetBlendColor`).
    SetBlendColor(Rgba8),
    /// Sets what happens to the alpha of a pixel before it is written
    /// (`gDPSetAlphaCompare`).
    SetAlphaCompare(AlphaCompare),
    /// Sets the dither of the colour of a pixel (`gDPSetColorDither`).
    SetColorDither(ColorDither),
    /// Sets whether the RDP keeps one or several primitives in its pipeline
    /// (`gDPPipelineMode`).
    SetPipelineMode(PipelineMode),
    /// Loads one light of a look-at (the two lights, 16 bytes each, that
    /// environment mapping reads its axes from) into the RSP
    /// (`gSPLookAtX`, `gSPLookAtY`); `light` is that light's address.
    SetLookAt {
        /// Which of the two lights.
        axis: LookAtAxis,
        /// The light.
        light: Address,
    },
    /// Sets the fog colour (`gDPSetFogColor`).
    SetFogColor(Rgba8),
    /// Sets the multiplier and the offset the RSP turns the depth of a
    /// vertex into its fog factor with (`gSPFogFactor`).
    SetFogFactor {
        /// The multiplier (`fm`, 16 bits).
        multiplier: i16,
        /// The offset (`fo`, 16 bits).
        offset: i16,
    },
    /// Turns texturing on or off and sets the scale of the texture
    /// coordinates (`gSPTexture`).
    Texture {
        /// The scale of s, in 1/65536 (a scale of 1 is 0xFFFF).
        scale_s: u16,
        /// The scale of t, in 1/65536.
        scale_t: u16,
        /// The number of mipmap levels minus one (3 bits).
        level: u8,
        /// The first tile of the texture (3 bits).
        tile: TileIndex,
        /// Texturing on (`G_ON`) or off (`G_OFF`).
        on: bool,
    },
    /// Sets how the RDP chooses the level of a texture
    /// (`gDPSetTextureLOD`).
    SetTextureLod(TextureLod),
    /// Loads vertices from memory into the RSP's vertex buffer
    /// (`gSPVertex`).
    LoadVertices {
        /// The first vertex in memory.
        vertices: Address,
        /// How many vertices (8 bits).
        count: u8,
        /// The index in the RSP's buffer of the first vertex (7 bits).
        first: u8,
    },
    /// Draws two triangles of the vertices in the RSP's buffer
    /// (`gSP2Triangles` with both flags 0). Each triangle is three indices
    /// of the buffer (7 bits each).
    Triangles2 {
        /// The corners of the first triangle.
        first: [u8; 3],
        /// The corners of the second triangle.
        second: [u8; 3],
    },
}

impl Command {
    /// How many commands of the microcode this command is, which is the
    /// room it takes in the original's buffer (8 bytes each): three for a
    /// texture rectangle, one for every other command.
    pub const fn slots(&self) -> usize {
        match self {
            Command::TextureRectangle { .. } => 3,
            _ => 1,
        }
    }

    /// The `gDPLoadBlock` of the arguments as the macro uses them: the last
    /// texel is limited to 2047 (`G_TX_LDBLK_MAX_TXL`, the build is not for
    /// hardware version 1), and every field keeps its low 12 bits.
    pub const fn load_block(
        tile: TileIndex,
        left: i32,
        top: i32,
        last_texel: i32,
        dxt: i32,
    ) -> Command {
        let last_texel = if last_texel < 2047 { last_texel } else { 2047 };
        Command::LoadBlock {
            tile,
            left: (left & 0xFFF) as u16,
            top: (top & 0xFFF) as u16,
            last_texel: (last_texel & 0xFFF) as u16,
            dxt: (dxt & 0xFFF) as u16,
        }
    }

    /// The texture rectangle `gSPScisTextureRectangle` makes of its
    /// arguments: edges in quarter pixels, texture coordinates in 1/32
    /// texels and steps in 1/1024 texels.
    ///
    /// The macro clips the rectangle at the left and the top of the
    /// screen: a negative edge (read as 16 bits) becomes 0, and the texture
    /// coordinate is moved on by the part that was cut off (the cut-off
    /// distance times the step, shifted right by 7 and limited to the
    /// step's direction). It tests the top edge as it is given and the left
    /// edge as 16 bits. Every field keeps its low bits (12 for an edge, 16
    /// for a coordinate or step).
    #[allow(clippy::too_many_arguments)]
    pub const fn scissored_texture_rectangle(
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        tile: TileIndex,
        s: i32,
        t: i32,
        ds_dx: i32,
        dt_dy: i32,
    ) -> Command {
        /// The part of a texture coordinate that the clipped edge skips.
        const fn skipped(edge: i32, step: i32) -> i32 {
            let product = ((edge as i16 as i32) * (step as i16 as i32)) >> 7;
            if (step as i16) < 0 {
                if product > 0 { product } else { 0 }
            } else if product < 0 {
                product
            } else {
                0
            }
        }
        /// An edge as 16 bits, at least 0.
        const fn clipped(edge: i32) -> ScreenCoord {
            let edge = edge as i16;
            ScreenCoord::from_quarters_wrapping(if edge > 0 { edge as i32 } else { 0 })
        }
        let s_skipped = if (left as i16) < 0 {
            skipped(left, ds_dx)
        } else {
            0
        };
        let t_skipped = if top < 0 { skipped(top, dt_dy) } else { 0 };
        Command::TextureRectangle {
            tile,
            left: clipped(left),
            top: clipped(top),
            right: clipped(right),
            bottom: clipped(bottom),
            s: s.wrapping_sub(s_skipped) as i16,
            t: t.wrapping_sub(t_skipped) as i16,
            ds_dx: ds_dx as i16,
            dt_dy: dt_dy as i16,
        }
    }
}

/// A display list: the commands in the order they were written.
///
/// A list may have a capacity, as the buffers of the frame have
/// (`bt_render::gfx::arena`): the room for this many commands of the
/// microcode. The original's buffers are fixed and nothing checks them; a
/// list that outgrows its capacity panics (R-4.11).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DisplayList {
    commands: Vec<Command>,
    /// The room in commands of the microcode, if the list is bounded.
    capacity: Option<usize>,
    /// The room taken ([`Command::slots`] of every command).
    slots: usize,
}

impl DisplayList {
    /// An empty list without a bound.
    pub const fn new() -> DisplayList {
        DisplayList {
            commands: Vec::new(),
            capacity: None,
            slots: 0,
        }
    }

    /// An empty list with room for `capacity` commands of the microcode.
    pub const fn with_capacity(capacity: usize) -> DisplayList {
        DisplayList {
            commands: Vec::new(),
            capacity: Some(capacity),
            slots: 0,
        }
    }

    /// Appends a command, as the original's `(*gfx)++` does.
    ///
    /// # Panics
    ///
    /// If the list has a capacity and the command does not fit. The
    /// original writes past its buffer there.
    pub fn push(&mut self, command: Command) {
        let slots = self.slots + command.slots();
        if let Some(capacity) = self.capacity {
            assert!(
                slots <= capacity,
                "the display list is full ({capacity} commands)"
            );
        }
        self.slots = slots;
        self.commands.push(command);
    }

    /// Empties the list, as the original does by putting its cursor back to
    /// the buffer's start. The capacity stays.
    pub fn clear(&mut self) {
        self.commands.clear();
        self.slots = 0;
    }

    /// The room for commands of the microcode, if the list is bounded.
    pub const fn capacity(&self) -> Option<usize> {
        self.capacity
    }

    /// The room taken, in commands of the microcode: the offset of the
    /// original's cursor from the buffer's start, divided by 8.
    pub const fn slots(&self) -> usize {
        self.slots
    }

    /// The commands, first written first.
    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    /// The number of commands.
    pub fn len(&self) -> usize {
        self.commands.len()
    }

    /// Whether the list has no command.
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_keeps_the_order_of_its_commands() {
        let mut list = DisplayList::new();
        assert!(list.is_empty());
        list.push(Command::PipeSync);
        list.push(Command::EndList);
        assert_eq!(list.len(), 2);
        assert_eq!(list.commands(), [Command::PipeSync, Command::EndList]);
        assert_ne!(list, DisplayList::default());
    }

    fn rectangle(left: i32, top: i32, s: i32, t: i32, ds_dx: i32, dt_dy: i32) -> Command {
        Command::scissored_texture_rectangle(
            left,
            top,
            400,
            200,
            TileIndex::RENDER,
            s,
            t,
            ds_dx,
            dt_dy,
        )
    }

    fn parts(command: Command) -> (u16, u16, i16, i16) {
        match command {
            Command::TextureRectangle {
                left, top, s, t, ..
            } => (left.quarters(), top.quarters(), s, t),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_list_with_a_capacity_counts_the_room_of_its_commands() {
        let mut list = DisplayList::with_capacity(4);
        assert_eq!(list.capacity(), Some(4));
        list.push(Command::PipeSync);
        list.push(rectangle(0, 0, 0, 0, 1024, 1024));
        assert_eq!((list.len(), list.slots()), (2, 4));
        list.clear();
        assert_eq!((list.len(), list.slots(), list.capacity()), (0, 0, Some(4)));
        assert_eq!(DisplayList::new().capacity(), None);
    }

    #[test]
    #[should_panic(expected = "the display list is full")]
    fn a_full_list_takes_no_command() {
        let mut list = DisplayList::with_capacity(2);
        list.push(rectangle(0, 0, 0, 0, 1024, 1024));
    }

    #[test]
    fn a_texture_rectangle_inside_the_screen_is_taken_as_it_is() {
        assert_eq!(
            rectangle(128, 256, 1024, 2048, 1024, 1024),
            Command::TextureRectangle {
                tile: TileIndex::RENDER,
                left: ScreenCoord::from_quarters(128),
                top: ScreenCoord::from_quarters(256),
                right: ScreenCoord::from_quarters(400),
                bottom: ScreenCoord::from_quarters(200),
                s: 1024,
                t: 2048,
                ds_dx: 1024,
                dt_dy: 1024,
            }
        );
    }

    #[test]
    fn a_texture_rectangle_is_clipped_at_the_left_and_the_top() {
        // 16 quarter pixels cut off at a step of one texel per pixel:
        // (-16 * 1024) >> 7 = -128, which is taken from the coordinate.
        assert_eq!(parts(rectangle(-16, -8, 0, 0, 1024, 1024)), (0, 0, 128, 64));
        // A negative step counts only where the product is positive.
        assert_eq!(
            parts(rectangle(-16, -8, 0, 0, -1024, -1024)),
            (0, 0, -128, -64)
        );
        // The left edge is tested as 16 bits, the top edge as it is given.
        assert_eq!(
            parts(rectangle(0x1_FFF0, 0x1_FFF8, 0, 0, 1024, 1024)),
            (0, 0, 128, 0)
        );
        assert_eq!(parts(rectangle(0x8000, 0x8000, 0, 0, 1, 1)), (0, 0, 256, 0));
        // The fields keep their low bits.
        assert_eq!(
            parts(rectangle(0x1000, 0x1001, 0x1_0005, -1, 0, 0)),
            (0, 1, 5, -1)
        );
    }
}
