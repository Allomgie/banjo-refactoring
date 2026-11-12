//! Sprites, sprite animation and bitmap-font text.
//!
//! Ported from `core2/1E88E90.c` (`func_800AF614`; its accessors are
//! `bt_assets::texture`), `core2/1E91790.c` (the text printer; its weather
//! particles are `bt_render::particles`), `core2/1EAC810.c` (the fonts; its
//! cube culling is another module), `core2/1EBB4F0.c` (the sprite renderer),
//! `overlays/fx/fontstring.c` (the text control codes), `overlays/fx/kern.c`
//! (the kerned text), `core2/1E8F430.c` (the print queue) and
//! `core2/1EC2350.c` (the sprite frame animators): 113 functions, each compared
//! with the original in the runner (`port_tests::render_sprite`), except
//! [`print_queue::PrintState::queue`] and the pool defragmentation of the
//! animators ([`frame_animator::FrameAnimators::defragment`]), which the
//! harness cannot compare (see the notes of those modules).
//!
//! | Module | What it is | Original |
//! |---|---|---|
//! | [`font`] | the four fonts, the character to glyph mapping, the glyph widths | `core2/1EAC810.c`, 8 functions |
//! | [`frame_texture`] | the commands that load a sprite frame as a texture | `func_800AF614` |
//! | [`bitmap_font`] | the text printer: the style, the glyph, the string, the centred string | `core2/1E91790.c`, 18 functions |
//! | [`renderer`] | the sprite renderer: the settings, the culling, the billboards and the screen sprites | `core2/1EBB4F0.c`, 39 functions |
//! | [`text_codes`] | the control codes of the game's text format and the helpers that append them | `overlays/fx/fontstring.c`, 5 functions |
//! | [`kerned_text`] | the kerned layout and print of the title text | `overlays/fx/kern.c`, 7 functions |
//! | [`print_queue`] | the print queue, the style defaults, the control-code state machine, the character and icon draws | `core2/1E8F430.c`, 22 of 23 functions |
//! | [`frame_animator`] | the sprite frame animators and their pool | `core2/1EC2350.c`, 14 functions |
//!
//! # Not ported here
//!
//! `func_800B7448` of `core2/1E8F430.c`, which draws the whole print queue, is
//! deferred (`mapping/deferred.toml`): its asset loads need the asset cache with
//! its state in the case, or a stub keyed by asset id, which the oracle's
//! stubs do not offer yet.
//!
//! # Shape of the port
//!
//! The original's globals are owned structs that the caller passes in
//! ([`bitmap_font::TextStyle`], [`font::FontTable`],
//! [`renderer::SpriteRenderer`], [`kerned_text::KernedText`]). What the
//! original asks of the asset cache (`func_800D674C`, `func_800D6C34`) goes
//! through [`SpriteAssets`]; the pointers into sprite and font assets that
//! the display-list commands hold are [`Address::Asset`] values. The
//! initialised data of the build (the font table, the kerning table) is ROM
//! content and an argument of the functions that read it (R-1.10).
//!
//! The commands this module added to the foundation of `bt_render::gfx`:
//! `PopMatrix`, `TileSync`, `LoadBlock`, `LoadTlut`, `SetEnvColor`,
//! `SetBlendColor`, `SetAlphaCompare` and `SetColorDither`, with the
//! addresses [`Address::Asset`] and the static data `SpriteSetup`,
//! `TextSetup`, `TextEnd` and `TextGradientStrip`.

pub mod bitmap_font;
pub mod font;
pub mod frame_animator;
pub mod frame_texture;
pub mod kerned_text;
pub mod print_queue;
pub mod renderer;
pub mod text_codes;

use bt_assets::cache::AssetData;
use bt_assets::texture::{FRAME_ENTRY_SIZE, SpriteHeader, frame_entry_offset};

use crate::gfx::display_list::{Address, AssetId};

/// The asset cache as the sprite and text code asks for it. The methods name
/// the originals in their doc without an alias (porting guide §5): the
/// game's implementation is [`bt_assets::cache::AssetCache`].
pub trait SpriteAssets {
    /// The asset for `id`, loaded on a miss: the original's `func_800D674C`,
    /// which is [`bt_assets::cache::AssetCache::get`]. `None` if the cache
    /// cannot load it.
    fn asset(&mut self, id: i32) -> Option<AssetData>;

    /// Whether the cache holds the asset for `id`: the original's
    /// `func_800D6C34`, which is [`bt_assets::cache::AgedCache::contains`].
    fn is_cached(&mut self, id: i32) -> bool;
}

/// A sprite asset the cache holds: its bytes, and the id the commands name
/// it by. The original passes the asset's address around; the id is what the
/// platform needs to find the same block when it reads the display list
/// ([`Address::Asset`]).
#[derive(Debug, Clone)]
pub struct SpriteAsset {
    /// The asset's id.
    pub id: AssetId,
    /// The loaded bytes.
    pub data: AssetData,
}

/// A frame's entry in the sprite's frame directory ([`FRAME_ENTRY_SIZE`]
/// bytes at [`frame_entry_offset`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameEntry {
    /// The frame's horizontal offset (+0), added to the sprite's position
    /// by the screen draws.
    pub offset_x: i16,
    /// The frame's vertical offset (+2).
    pub offset_y: i16,
    /// The index of the frame's display list in the sprite's list of
    /// commands (+4), in commands of 8 bytes.
    pub display_list_index: i16,
    /// The offset of the palette from the frame's image (+6).
    pub palette_offset: i16,
    /// The offset of the frame's image from the sprite's image base (+8).
    pub image_offset: i32,
}

/// [`FRAME_ENTRY_SIZE`] as a length.
const FRAME_ENTRY_LEN: usize = FRAME_ENTRY_SIZE as usize;

impl SpriteAsset {
    /// A loaded sprite.
    pub fn new(id: AssetId, data: AssetData) -> SpriteAsset {
        SpriteAsset { id, data }
    }

    /// The header of the sprite (the accessors of `core2/1E88E90.c`).
    ///
    /// It is read from the bytes on each call, as the original reads the
    /// asset's memory: the block is shared with the cache and stays
    /// writable, and a batch keeps its sprite over several draws, so a copy
    /// made at construction could go stale. The draws read it once each.
    ///
    /// # Panics
    ///
    /// If the asset is shorter than its header.
    pub fn header(&self) -> SpriteHeader {
        SpriteHeader::parse(&self.data.bytes()).expect("a sprite asset holds its header")
    }

    /// The entry of `frame` in the frame directory
    /// ([`frame_entry_offset`]; the original reads the [`FRAME_ENTRY_SIZE`]
    /// bytes at that address).
    ///
    /// # Panics
    ///
    /// If the entry is not inside the asset.
    pub fn frame_entry(&self, frame: i32) -> FrameEntry {
        let bytes = self.data.bytes();
        let at = usize::try_from(frame_entry_offset(frame))
            .ok()
            .filter(|at| at + FRAME_ENTRY_LEN <= bytes.len())
            .expect("the frame entry is inside the sprite asset");
        let half = |offset: usize| i16::from_be_bytes([bytes[at + offset], bytes[at + offset + 1]]);
        FrameEntry {
            offset_x: half(0),
            offset_y: half(2),
            display_list_index: half(4),
            palette_offset: half(6),
            image_offset: i32::from_be_bytes([
                bytes[at + 8],
                bytes[at + 9],
                bytes[at + 10],
                bytes[at + 11],
            ]),
        }
    }

    /// The address of the place `offset` bytes into the asset.
    pub fn address(&self, offset: i32) -> Address {
        Address::Asset {
            asset: self.id,
            offset,
        }
    }
}
