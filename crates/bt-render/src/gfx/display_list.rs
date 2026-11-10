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

pub use super::address::{Address, FrameBuffer, ImageHandle, Segment, SegmentAddress, StaticData};
pub use super::combine::CombineMode;
pub use super::modes::{
    CycleType, FillColor, GeometryMode, ImageFormat, PixelSize, RenderMode, ScissorMode,
    ScreenCoord, TextureFilter, TextureLut,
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
}

/// A display list: the commands in the order they were written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DisplayList {
    commands: Vec<Command>,
}

impl DisplayList {
    /// An empty list.
    pub const fn new() -> DisplayList {
        DisplayList {
            commands: Vec::new(),
        }
    }

    /// Appends a command, as the original's `(*gfx)++` does.
    pub fn push(&mut self, command: Command) {
        self.commands.push(command);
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
}
