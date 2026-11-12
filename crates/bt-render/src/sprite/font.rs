//! The four bitmap fonts: descriptors, the character to glyph mapping and
//! the glyph widths (`core2/1EAC810.c`, the font part; the cube culling of
//! the same TU is not part of this module).
//!
//! # What the original does
//!
//! `D_8011B560` is a table of four font descriptors: the asset id of the
//! font's glyph sheet, the default glyph width, and the sheet once it has
//! been asked for (the cache's pointer, 0 until then). The character to
//! glyph mapping has four *encodings*; the text printers use the font number
//! as the encoding, so font 0 is the ASCII range, font 1 the game's own
//! character set, font 2 a raw byte and font 3 digits with a fallback glyph.
//! The own character set is a string (`D_8011B580`) that `func_800D34A0`
//! turns, once at start-up, into a table from character to position in the
//! string (`D_8012B370`, 128 signed bytes, -1 for a character that is not in
//! the set).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800D34A0` | [`FontTable::build_glyph_map`] |
//! | `func_800D3524` | [`FontTable::texture`] |
//! | `func_800D3574` | [`FontTable::scaled_default_width`] |
//! | `func_800D35BC` | [`FontTable::default_width`] |
//! | `func_800D35D0` | [`FontTable::glyph_index`] |
//! | `func_800D36A8` | [`FontTable::drop_textures`] |
//! | `func_800D36C4` | [`FontTable::glyph_width`] |
//! | `func_800D3724` | [`FontTable::is_loaded`] |
//!
//! # Where the state went
//!
//! | Original | Rust |
//! |---|---|
//! | `D_8011B560[i].asset_id`, `.width` | [`FontDescriptor`], the initial values are ROM content (R-1.10): the owner reads them and passes them to [`FontTable::new`] |
//! | `D_8011B560[i].texture` | [`FontTable::fonts`], the `texture` of each [`Font`] |
//! | `D_8011B580` (the character set) | the argument of [`FontTable::build_glyph_map`], ROM content |
//! | `D_8012B370` | [`FontTable::glyph_map`], all zero until the map is built (bss) |
//!
//! # Equivalence decisions
//!
//! * **The glyph sheet is an [`AssetData`].** The original keeps the cache's
//!   pointer; the sheet is asked for through [`SpriteAssets::asset`] (the
//!   original's `func_800D674C`) and then lives in the font. "Not loaded" is
//!   `None`, which is the original's 0.
//! * **`func_800D36C4` takes the character.** The decomp declares it with one
//!   parameter and calls `func_800D35D0` without arguments, which works
//!   because `$a0` still holds the font and `$a1` the character (D finding,
//!   the three callers pass both). The port has both parameters. The font
//!   number is also the encoding.
//! * **No glyph is `None`.** `func_800D35D0` returns -1 for a character
//!   without a glyph and for an encoding other than 0 to 3; the port returns
//!   `Option<u8>` (every glyph is below 0x100), and the oracle's adapter
//!   writes -1 for `None`. The encodings are named inside the module
//!   (`Encoding`); the callers keep passing the font number.
//! * **`func_800D3724` answers a flag.** It returns 1 for a font whose sheet
//!   was never asked for, else the cache's answer, which the port's
//!   [`SpriteAssets::is_cached`] gives as a `bool`; the port returns `bool`.
//! * **An index outside the table panics.** The original indexes `D_8011B560`
//!   with the font number unchecked, and reads the glyph map with the
//!   character unchecked. The callers pass the fonts 0 to 3 and characters of
//!   one byte; the port panics on anything else, where the original reads
//!   whatever lies behind the table (G, latent).
//! * **The width of a glyph is read from the sheet.** The original reads the
//!   byte at +2 of the glyph's entry in the sheet. A sheet that is too short
//!   for the glyph panics in the port (the original reads past it); no sheet
//!   of the game is.

use bt_assets::cache::AssetData;
use bt_assets::texture::{GLYPH_ENTRY_SIZE, glyph_entry_offset};
use bt_core::math::float::truncate_to_i32;

use super::SpriteAssets;
use crate::gfx::display_list::AssetId;

/// The number of fonts (`D_8011B560` has four entries).
pub const FONT_COUNT: usize = 4;

/// The characters the glyph map covers: the ASCII range (`D_8012B370` has 128
/// entries).
pub const GLYPH_MAP_SIZE: usize = 128;

/// A glyph's entry in a font's glyph sheet ([`GLYPH_ENTRY_SIZE`] bytes at
/// [`glyph_entry_offset`]): the size of the glyph's pixels in the sheet, the
/// extent it is drawn with, and where its pixels are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphEntry {
    /// The width of the glyph's image in texels, which the texture image
    /// of the load names (+0).
    pub source_width: u8,
    /// The height of the glyph's image (+1), which centres the glyph
    /// vertically on the line.
    pub source_height: u8,
    /// The width the glyph is drawn with (+2), also the width of the glyph
    /// in the proportional spacing.
    pub width: u8,
    /// The height the glyph is drawn with (+3).
    pub height: u8,
    /// The offset of the glyph's pixels from the sheet's data base (+4).
    pub image_offset: i32,
}

/// [`GLYPH_ENTRY_SIZE`] as a length.
const GLYPH_ENTRY_LEN: usize = GLYPH_ENTRY_SIZE as usize;

/// Where in a glyph's entry its drawn width ([`GlyphEntry::width`]) is.
const WIDTH_OFFSET: usize = 2;

impl GlyphEntry {
    /// The entry of glyph `glyph` in `sheet`.
    ///
    /// # Panics
    ///
    /// If the entry is not inside the sheet (the original reads past it).
    pub fn read(sheet: &AssetData, glyph: i32) -> GlyphEntry {
        let bytes = sheet.bytes();
        let at = usize::try_from(glyph_entry_offset(glyph))
            .ok()
            .filter(|at| at + GLYPH_ENTRY_LEN <= bytes.len())
            .expect("the glyph entry is inside the sheet");
        GlyphEntry {
            source_width: bytes[at],
            source_height: bytes[at + 1],
            width: bytes[at + WIDTH_OFFSET],
            height: bytes[at + 3],
            image_offset: i32::from_be_bytes([
                bytes[at + 4],
                bytes[at + 5],
                bytes[at + 6],
                bytes[at + 7],
            ]),
        }
    }

    /// The drawn width of glyph `glyph` in `sheet`: the one byte of the entry
    /// the width lookup reads.
    ///
    /// # Panics
    ///
    /// If that byte is not inside the sheet (the original reads past it).
    pub fn width_of(sheet: &AssetData, glyph: u8) -> u8 {
        let at = usize::try_from(glyph_entry_offset(i32::from(glyph)))
            .expect("the entry of a glyph lies after the sheet's start")
            + WIDTH_OFFSET;
        *sheet
            .bytes()
            .get(at)
            .expect("the glyph's width is inside the sheet")
    }
}

/// The four ways a character becomes a glyph; a text printer's font number
/// is its encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Encoding {
    /// 0: the ASCII range from `!` to `z`, glyph = character - 0x21.
    Ascii,
    /// 1: the game's own character set, through the glyph map; lower case
    /// letters are upper case.
    CharacterSet,
    /// 2: any byte from 1 to 0xFC is its own glyph.
    Bytes,
    /// 3: the digits are glyphs 0 to 9 (and `:` 10); everything else is glyph
    /// 11.
    Digits,
}

impl Encoding {
    /// The encoding with the number `number`, if there is one.
    fn of(number: i32) -> Option<Encoding> {
        match number {
            0 => Some(Encoding::Ascii),
            1 => Some(Encoding::CharacterSet),
            2 => Some(Encoding::Bytes),
            3 => Some(Encoding::Digits),
            _ => None,
        }
    }
}

/// The part of a font descriptor that the ROM holds: which asset is the
/// font's glyph sheet and how wide its glyphs are by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontDescriptor {
    /// The asset id of the glyph sheet.
    pub asset_id: i16,
    /// The width of a glyph that has none of its own, in pixels.
    pub default_width: u8,
}

/// One font: its descriptor and its glyph sheet once it has been asked for.
#[derive(Debug, Clone)]
pub struct Font {
    /// What the ROM says of the font.
    pub descriptor: FontDescriptor,
    /// The glyph sheet, loaded on first use; `None` is the original's 0.
    pub texture: Option<AssetData>,
}

/// The table of the four fonts and the glyph map of the own character set.
#[derive(Debug, Clone)]
pub struct FontTable {
    /// The four fonts (`D_8011B560`).
    pub fonts: [Font; FONT_COUNT],
    /// For each character of the ASCII range, its position in the character
    /// set, or -1 (`D_8012B370`). All zero until [`FontTable::build_glyph_map`]
    /// has run.
    pub glyph_map: [i8; GLYPH_MAP_SIZE],
}

impl FontTable {
    /// The table as the game starts it: the descriptors from the ROM, no
    /// sheet loaded, the glyph map not built.
    pub fn new(descriptors: [FontDescriptor; FONT_COUNT]) -> FontTable {
        FontTable {
            fonts: descriptors.map(|descriptor| Font {
                descriptor,
                texture: None,
            }),
            glyph_map: [0; GLYPH_MAP_SIZE],
        }
    }

    /// Builds the glyph map of the own character set (`func_800D34A0`): for
    /// each of the 128 characters the position of its first occurrence in
    /// `charset`, or -1. `charset` is the string up to its first zero byte, or
    /// the whole slice if it has none.
    #[doc(alias = "func_800D34A0")]
    pub fn build_glyph_map(&mut self, charset: &[u8]) {
        let length = charset
            .iter()
            .position(|&byte| byte == 0)
            .unwrap_or(charset.len());
        let charset = &charset[..length];
        for (character, slot) in self.glyph_map.iter_mut().enumerate() {
            *slot = match charset
                .iter()
                .position(|&byte| usize::from(byte) == character)
            {
                // The original stores the index into a signed byte.
                Some(index) => index as i8,
                None => -1,
            };
        }
    }

    /// The asset of `font`'s glyph sheet.
    ///
    /// # Panics
    ///
    /// If `font` is not a font number (see the module doc).
    pub fn asset_id(&self, font: i32) -> AssetId {
        AssetId(u32::from(
            self.fonts[font as usize].descriptor.asset_id as u16,
        ))
    }

    /// The glyph sheet of `font`, asked for through `assets` on first use
    /// (`func_800D3524`). `None` if the sheet cannot be loaded; the font then
    /// asks again next time.
    ///
    /// # Panics
    ///
    /// If `font` is not a font number (see the module doc).
    #[doc(alias = "func_800D3524")]
    pub fn texture(&mut self, font: i32, assets: &mut impl SpriteAssets) -> Option<AssetData> {
        let entry = &mut self.fonts[font as usize];
        if entry.texture.is_none() {
            entry.texture = assets.asset(i32::from(entry.descriptor.asset_id));
        }
        entry.texture.clone()
    }

    /// The default glyph width of `font` scaled by 0.8, truncated
    /// (`func_800D3574`).
    ///
    /// # Panics
    ///
    /// If `font` is not a font number.
    #[doc(alias = "func_800D3574")]
    pub fn scaled_default_width(&self, font: i32) -> i32 {
        truncate_to_i32(f32::from(self.fonts[font as usize].descriptor.default_width) * 0.8_f32)
    }

    /// The default glyph width of `font` (`func_800D35BC`).
    ///
    /// # Panics
    ///
    /// If `font` is not a font number.
    #[doc(alias = "func_800D35BC")]
    pub fn default_width(&self, font: i32) -> u8 {
        self.fonts[font as usize].descriptor.default_width
    }

    /// The glyph of character `ch` in `encoding`, or `None` if there is none
    /// (`func_800D35D0`). The encodings are 0 (the ASCII range from `!` to
    /// `z`, glyph = character - 0x21), 1 (the own character set through the
    /// glyph map; lower case letters are upper case), 2 (any byte from 1 to
    /// 0xFC is its own glyph) and 3 (the digits are glyphs 0 to 9; everything
    /// else is glyph 11); any other number has no glyphs.
    ///
    /// # Panics
    ///
    /// In encoding 1 if `ch` is negative (the original reads in front of the
    /// map).
    #[doc(alias = "func_800D35D0")]
    pub fn glyph_index(&self, encoding: i32, ch: i32) -> Option<u8> {
        let glyph = match Encoding::of(encoding)? {
            Encoding::Ascii => (0x21..0x7B).contains(&ch).then(|| ch - 0x21),
            Encoding::CharacterSet => {
                // The original makes the letter upper case for every encoding
                // but 0 and 2; only the map's lookup tells the difference.
                let ch = if (0x61..0x7B).contains(&ch) {
                    ch - 0x20
                } else {
                    ch
                };
                if ch >= 0x80 {
                    return None;
                }
                let index = usize::try_from(ch)
                    .expect("a character of the own set is not negative: the original reads in front of the map");
                Some(i32::from(self.glyph_map[index]))
            }
            Encoding::Bytes => (ch > 0 && ch < 0xFD).then_some(ch),
            Encoding::Digits => Some(if (0x30..0x3B).contains(&ch) {
                ch - 0x30
            } else {
                0xB
            }),
        };
        glyph.and_then(|glyph| u8::try_from(glyph).ok())
    }

    /// Forgets every loaded glyph sheet (`func_800D36A8`), so the next use
    /// asks again.
    #[doc(alias = "func_800D36A8")]
    pub fn drop_textures(&mut self) {
        for font in &mut self.fonts {
            font.texture = None;
        }
    }

    /// The width of the glyph of `ch` in `font`, or the font's scaled default
    /// width if the character has no glyph or the sheet is not there
    /// (`func_800D36C4`). The font number is the encoding. The sheet is asked
    /// for even if the character has no glyph.
    ///
    /// # Panics
    ///
    /// If `font` is not a font number, or the sheet is too short for the
    /// glyph (see the module doc).
    #[doc(alias = "func_800D36C4")]
    pub fn glyph_width(&mut self, font: i32, ch: i32, assets: &mut impl SpriteAssets) -> i32 {
        let glyph = self.glyph_index(font, ch);
        let texture = self.texture(font, assets);
        match (texture, glyph) {
            (Some(texture), Some(glyph)) => i32::from(GlyphEntry::width_of(&texture, glyph)),
            _ => self.scaled_default_width(font),
        }
    }

    /// Whether the font's glyph sheet is usable: true if it has not been
    /// asked for yet (the original does not load it here), else whether the
    /// cache still holds it (`func_800D3724`).
    ///
    /// # Panics
    ///
    /// If `font` is not a font number.
    #[doc(alias = "func_800D3724")]
    pub fn is_loaded(&self, font: i32, assets: &mut impl SpriteAssets) -> bool {
        let entry = &self.fonts[font as usize];
        entry.texture.is_none() || assets.is_cached(i32::from(entry.descriptor.asset_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cache that has one sheet and counts the requests.
    struct Assets {
        sheet: Option<AssetData>,
        asked: Vec<i32>,
        cached: bool,
    }

    impl SpriteAssets for Assets {
        fn asset(&mut self, id: i32) -> Option<AssetData> {
            self.asked.push(id);
            self.sheet.clone()
        }

        fn is_cached(&mut self, _id: i32) -> bool {
            self.cached
        }
    }

    fn table() -> FontTable {
        FontTable::new([
            FontDescriptor {
                asset_id: 0x10,
                default_width: 8,
            },
            FontDescriptor {
                asset_id: 0x11,
                default_width: 0x10,
            },
            FontDescriptor {
                asset_id: 0x12,
                default_width: 0x10,
            },
            FontDescriptor {
                asset_id: 0x13,
                default_width: 6,
            },
        ])
    }

    #[test]
    fn the_glyph_map_holds_the_first_position_of_each_character() {
        let mut fonts = table();
        fonts.build_glyph_map(b"AB0A\0Z");
        assert_eq!(fonts.glyph_map[usize::from(b'A')], 0);
        assert_eq!(fonts.glyph_map[usize::from(b'B')], 1);
        assert_eq!(fonts.glyph_map[usize::from(b'0')], 2);
        // The string ends at the zero.
        assert_eq!(fonts.glyph_map[usize::from(b'Z')], -1);
        assert_eq!(fonts.glyph_map[0], -1);
        assert_eq!(fonts.glyph_map[127], -1);
    }

    #[test]
    fn the_encodings_map_characters_to_glyphs() {
        let mut fonts = table();
        fonts.build_glyph_map(b"01AB");
        // Encoding 0: '!' to 'z', lower case stays.
        assert_eq!(fonts.glyph_index(0, 0x21), Some(0));
        assert_eq!(fonts.glyph_index(0, 0x7A), Some(0x59));
        assert_eq!(fonts.glyph_index(0, 0x20), None);
        assert_eq!(fonts.glyph_index(0, 0x7B), None);
        // Encoding 1: through the map, lower case becomes upper case.
        assert_eq!(fonts.glyph_index(1, i32::from(b'A')), Some(2));
        assert_eq!(fonts.glyph_index(1, i32::from(b'b')), Some(3));
        assert_eq!(fonts.glyph_index(1, i32::from(b'C')), None);
        assert_eq!(fonts.glyph_index(1, 0x80), None);
        // Encoding 2: a byte is its own glyph from 1 to 0xFC.
        assert_eq!(fonts.glyph_index(2, 0), None);
        assert_eq!(fonts.glyph_index(2, 1), Some(1));
        assert_eq!(fonts.glyph_index(2, 0xFC), Some(0xFC));
        assert_eq!(fonts.glyph_index(2, 0xFD), None);
        assert_eq!(fonts.glyph_index(2, 0x61), Some(0x61));
        // Encoding 3: digits, else glyph 11.
        assert_eq!(fonts.glyph_index(3, 0x30), Some(0));
        assert_eq!(fonts.glyph_index(3, 0x3A), Some(10));
        assert_eq!(fonts.glyph_index(3, 0x3B), Some(0xB));
        assert_eq!(fonts.glyph_index(3, 0x41), Some(0xB));
        // No other encoding has glyphs.
        assert_eq!(fonts.glyph_index(4, 0x41), None);
        assert_eq!(fonts.glyph_index(-1, 0x41), None);
    }

    #[test]
    fn a_sheet_is_asked_for_once_and_dropped_on_request() {
        let mut fonts = table();
        let mut assets = Assets {
            sheet: Some(AssetData::from_vec(vec![0; 64])),
            asked: Vec::new(),
            cached: true,
        };
        assert!(fonts.is_loaded(2, &mut assets));
        assert!(fonts.texture(2, &mut assets).is_some());
        assert!(fonts.texture(2, &mut assets).is_some());
        assert_eq!(assets.asked, [0x12]);
        assert!(fonts.is_loaded(2, &mut assets));
        assets.cached = false;
        assert!(!fonts.is_loaded(2, &mut assets));
        fonts.drop_textures();
        assert!(fonts.is_loaded(2, &mut assets));
        // A sheet that cannot be loaded is asked for again.
        assets.sheet = None;
        assert!(fonts.texture(1, &mut assets).is_none());
        assert!(fonts.texture(1, &mut assets).is_none());
        assert_eq!(assets.asked, [0x12, 0x11, 0x11]);
    }

    #[test]
    fn a_width_comes_from_the_sheet_or_from_the_default() {
        let mut sheet = vec![0u8; 0x80];
        // Glyph 1's entry is at 0xC + 8.
        sheet[0xC + 8 + 2] = 13;
        let mut fonts = table();
        let mut assets = Assets {
            sheet: Some(AssetData::from_vec(sheet)),
            asked: Vec::new(),
            cached: true,
        };
        // Font 2 is the raw byte encoding: character 1 is glyph 1.
        assert_eq!(fonts.glyph_width(2, 1, &mut assets), 13);
        // No glyph for 0: the default width 0x10 * 0.8 = 12.8 truncated.
        assert_eq!(fonts.glyph_width(2, 0, &mut assets), 12);
        assert_eq!(fonts.scaled_default_width(0), 6);
        assert_eq!(fonts.default_width(3), 6);
        // Without a sheet the default applies even for a glyph.
        let mut fonts = table();
        let mut assets = Assets {
            sheet: None,
            asked: Vec::new(),
            cached: true,
        };
        assert_eq!(fonts.glyph_width(2, 1, &mut assets), 12);
    }
}
