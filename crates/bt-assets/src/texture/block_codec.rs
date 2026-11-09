//! The block texture decoder: images stored as 4x4 tiles of two endpoint
//! colours and 2-bit indices, in the manner of S3TC.
//!
//! Ported from `overlays/gl/rtc.c` (the `glrtc` overlay): `glrtc_entrypoint_0`
//! and the five `static` functions it calls. All six are ported; the overlay
//! has nothing else. No caller in the game (decomp `dd255b2`): the entry
//! point is reachable only through its overlay trampoline, and no asset the
//! port knows of is stored this way, so the decoder is tested on constructed
//! images, not on assets (see the report).
//!
//! # The format
//!
//! An image is a three-byte header, then the tiles row by row:
//!
//! | Offset | Content |
//! |---|---|
//! | 0 | the [`BlockFormat`] |
//! | 1 | the number of tiles across |
//! | 2 | the number of tiles down |
//! | 3 | the tiles |
//!
//! A tile has two endpoint colours and, for each colour channel, 16 two-bit
//! indices (one 32-bit word, most significant byte first, the first pixel in
//! the lowest bits) that pick one of four values: the endpoints and the two
//! values at a third and two thirds between them. A channel whose endpoints
//! are equal has no index word and takes the endpoint everywhere.
//!
//! | Format | Output pixel | Tile bytes |
//! |---|---|---|
//! | [`BlockFormat::Rgba5551`] | 16 bits, RGBA 5551 | two 16-bit endpoints, one index word |
//! | [`BlockFormat::Rgba8888FromRgba5551`] | 4 bytes, R G B A | two 16-bit endpoints, one index word for each of R, G, B whose endpoints differ |
//! | [`BlockFormat::Rgba8888`] | 4 bytes, R G B A | five bytes of two 4x5-bit endpoints, one index word for each of R, G, B, A whose endpoints differ |
//!
//! The output is the image row by row, `4 * tiles across` pixels per row,
//! 16-bit pixels most significant byte first.
//!
//! # Equivalence decisions
//!
//! * **The output is a byte slice.** The original writes through a pointer
//!   into a buffer the caller supplies; [`decode`] writes into a `&mut [u8]`
//!   that must hold the whole image (`16 * tiles across * tiles down` pixels).
//!   It writes the same bytes and no others.
//! * **Short input stops the port.** A slice that ends before the tiles do, or
//!   an output that is too small, makes [`decode`] panic. The original would
//!   read past the end of the data, or write past the end of the buffer; no
//!   caller exists, so no such call is known.
//! * **An unknown format does nothing,** as in the original, where the format
//!   byte selects a `switch` without a default.
//! * **The unused bytes of the endpoints.** The format 2 tile builds its
//!   endpoints in a local union whose top byte is never set; only the low 20
//!   bits of each endpoint are used, so the port does not model the byte.
//! * **Format 1 writes red into the alpha channel** (G finding, see the
//!   report): after the three colour channels, the original makes a fourth
//!   call for the alpha channel with the plane of the red channel and no
//!   indices. The value of the alpha endpoint (255) is stored and never used.
//!
//! # Findings
//!
//! See `reports/porting/bt_assets/texture/block_codec.md`.

/// The size of a tile in pixels, in each direction.
pub const TILE_SIZE: usize = 4;

/// How a block image stores its tiles: the first byte of the image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BlockFormat {
    /// 16-bit RGBA 5551 pixels; the endpoints are 16-bit RGBA 5551 colours and
    /// one index plane picks a whole pixel (the alpha bit is the low bit of
    /// the interpolated values).
    Rgba5551 = 0,
    /// 32-bit RGBA pixels from 16-bit RGBA 5551 endpoints, one index plane
    /// for each colour channel.
    Rgba8888FromRgba5551 = 1,
    /// 32-bit RGBA pixels from endpoints of four 5-bit channels, one index
    /// plane for each channel including alpha.
    Rgba8888 = 2,
}

impl BlockFormat {
    /// The format a header byte names, `None` for any other value.
    pub fn from_byte(byte: u8) -> Option<BlockFormat> {
        match byte {
            0 => Some(BlockFormat::Rgba5551),
            1 => Some(BlockFormat::Rgba8888FromRgba5551),
            2 => Some(BlockFormat::Rgba8888),
            _ => None,
        }
    }

    /// The bytes of one output pixel.
    pub fn bytes_per_pixel(self) -> usize {
        match self {
            BlockFormat::Rgba5551 => 2,
            BlockFormat::Rgba8888FromRgba5551 | BlockFormat::Rgba8888 => 4,
        }
    }
}

/// A cursor over the tile data.
struct Source<'a> {
    data: &'a [u8],
    position: usize,
}

impl Source<'_> {
    /// The next `N` bytes.
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let bytes = self.data[self.position..self.position + N]
            .try_into()
            .expect("a slice of N bytes");
        self.position += N;
        bytes
    }

    /// The next big-endian 16-bit word.
    fn take_u16(&mut self) -> u16 {
        u16::from_be_bytes(self.take())
    }

    /// The next big-endian 32-bit word: an index plane.
    fn take_u32(&mut self) -> u32 {
        u32::from_be_bytes(self.take())
    }
}

/// Decodes a block image into `out`.
///
/// `data` is the whole image, header included; `out` receives the pixels (see
/// the module doc for the layout) and must be large enough for all of them.
///
/// # Panics
///
/// If `data` ends before the last tile, or `out` is too small for the image.
#[doc(alias = "glrtc_entrypoint_0")]
pub fn decode(data: &[u8], out: &mut [u8]) {
    let (across, down) = (usize::from(data[1]), usize::from(data[2]));
    let Some(format) = BlockFormat::from_byte(data[0]) else {
        return;
    };
    let stride = across * TILE_SIZE;
    let mut source = Source { data, position: 3 };
    for tile_row in 0..down {
        for tile_column in 0..across {
            let pixel = tile_row * TILE_SIZE * stride + tile_column * TILE_SIZE;
            let at = pixel * format.bytes_per_pixel();
            match format {
                BlockFormat::Rgba5551 => decode_tile_rgba5551(&mut source, out, at, stride),
                BlockFormat::Rgba8888FromRgba5551 => {
                    decode_tile_rgba8888_from_rgba5551(&mut source, out, at, stride)
                }
                BlockFormat::Rgba8888 => decode_tile_rgba8888(&mut source, out, at, stride),
            }
        }
    }
}

/// A tile of [`BlockFormat::Rgba5551`]: the tile's first pixel is at byte `at`
/// of `out`, a row of the image is `stride` pixels.
#[doc(alias = "func_80800170_glrtc")]
fn decode_tile_rgba5551(source: &mut Source, out: &mut [u8], at: usize, stride: usize) {
    let first = source.take_u16();
    let second = source.take_u16();
    // The middle entries start as 1: the alpha bit, which the interpolation
    // of the colour channels leaves alone.
    let mut palette = [first, 1, 1, second];
    for mask in [0xF800, 0x7C0, 0x3E] {
        interpolate_channel(&mut palette, mask);
    }
    let mut indices = source.take_u32();
    for y in 0..TILE_SIZE {
        for x in 0..TILE_SIZE {
            let pixel = &mut out[at + (y * stride + x) * 2..][..2];
            pixel.copy_from_slice(&palette[(indices & 3) as usize].to_be_bytes());
            indices >>= 2;
        }
    }
}

/// Fills the two middle entries of a 16-bit palette with the values a third
/// and two thirds from the first to the last, for the channel `mask` selects.
#[doc(alias = "func_808002C8_glrtc")]
fn interpolate_channel(palette: &mut [u16; 4], mask: u16) {
    let low = palette[0] & mask;
    let high = palette[3] & mask;
    let step = (((i32::from(high) - i32::from(low)) / 3) & i32::from(mask)) as u16;
    // Both sums are int expressions in the original; their carries out of the
    // 16 bits are cut off by the store.
    palette[1] = (i32::from(palette[1]) | (i32::from(low) + i32::from(step))) as u16;
    palette[2] = (i32::from(palette[2]) | (i32::from(high) - i32::from(step))) as u16;
}

/// A tile of [`BlockFormat::Rgba8888FromRgba5551`]: the tile's first pixel is
/// at byte `at` of `out`, a row of the image is `stride` pixels.
#[doc(alias = "func_8080031C_glrtc")]
fn decode_tile_rgba8888_from_rgba5551(
    source: &mut Source,
    out: &mut [u8],
    at: usize,
    stride: usize,
) {
    let first = source.take_u16();
    let second = source.take_u16();
    // One row per colour channel: [first endpoint, -, -, second endpoint].
    // The two middle entries are filled in by the plane writer. The original
    // also stores 255 as the alpha endpoints, which nothing reads.
    let mut channels = [[0u8; 4]; 3];
    for (channel, row) in channels.iter_mut().enumerate() {
        row[0] = widen_5551_channel(first, channel);
        row[3] = widen_5551_channel(second, channel);
    }
    for (channel, row) in channels.iter_mut().enumerate() {
        let indices = if row[0] == row[3] {
            0
        } else {
            source.take_u32()
        };
        write_channel(out, at, channel, stride, row, indices);
    }
    // The original makes a fourth call for the alpha channel, but passes the
    // plane of the red channel: every pixel's alpha becomes the first red
    // endpoint, not 255.
    write_channel(out, at, 3, stride, &mut channels[0], 0);
}

/// One colour channel of a 16-bit RGBA 5551 colour as a byte: the five bits
/// stay in place, the low three bits of the byte are zero.
fn widen_5551_channel(color: u16, channel: usize) -> u8 {
    match channel {
        0 => ((color & 0xF800) >> 8) as u8,
        1 => ((color & 0x7C0) >> 3) as u8,
        _ => ((color & 0x3E) << 2) as u8,
    }
}

/// A tile of [`BlockFormat::Rgba8888`]: the tile's first pixel is at byte `at`
/// of `out`, a row of the image is `stride` pixels.
#[doc(alias = "func_80800474_glrtc")]
fn decode_tile_rgba8888(source: &mut Source, out: &mut [u8], at: usize, stride: usize) {
    let [b0, b1, b2, b3, b4] = source.take::<5>();
    // Two 20-bit endpoints of four 5-bit channels, the first channel in the
    // lowest bits. The first endpoint is the first 20 bits of the five bytes
    // read as a little-endian number, the second the next 20.
    let mut first = u32::from(b2 & 0xF) << 16 | u32::from(b1) << 8 | u32::from(b0);
    let mut second = (u32::from(b4) << 16 | u32::from(b3) << 8 | u32::from(b2)) >> 4;
    for channel in 0..4 {
        let low = ((first << 3) & 0xFF) as u8;
        first >>= 5;
        let high = ((second << 3) & 0xFF) as u8;
        second >>= 5;
        let mut plane = [low, 0, 0, high];
        let indices = if high == low { 0 } else { source.take_u32() };
        write_channel(out, at, channel, stride, &mut plane, indices);
    }
}

/// Writes one channel of a 4x4 tile into 32-bit pixels: `plane` holds the
/// first and last value in its first and last byte, the indices pick one of
/// the four per pixel. The two middle values are filled in first, unless the
/// indices are all zero (they are never read then).
#[doc(alias = "func_808005B0_glrtc")]
fn write_channel(
    out: &mut [u8],
    at: usize,
    channel: usize,
    stride: usize,
    plane: &mut [u8; 4],
    mut indices: u32,
) {
    if indices != 0 {
        // The original keeps the quotient in a `char`; the stores below only
        // see it modulo 256.
        let step = ((i32::from(plane[3]) - i32::from(plane[0])) / 3) as i8 as u8;
        plane[1] = plane[0].wrapping_add(step);
        plane[2] = plane[3].wrapping_sub(step);
    }
    for y in 0..TILE_SIZE {
        for x in 0..TILE_SIZE {
            out[at + (y * stride + x) * 4 + channel] = plane[(indices & 3) as usize];
            indices >>= 2;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The header of an image of one tile.
    fn header(format: u8) -> Vec<u8> {
        vec![format, 1, 1]
    }

    #[test]
    fn the_formats_have_the_values_of_the_header_byte() {
        assert_eq!(BlockFormat::from_byte(0), Some(BlockFormat::Rgba5551));
        assert_eq!(
            BlockFormat::from_byte(1),
            Some(BlockFormat::Rgba8888FromRgba5551)
        );
        assert_eq!(BlockFormat::from_byte(2), Some(BlockFormat::Rgba8888));
        assert_eq!(BlockFormat::from_byte(3), None);
        assert_eq!(BlockFormat::Rgba5551 as u8, 0);
        assert_eq!(BlockFormat::Rgba8888 as u8, 2);
    }

    #[test]
    fn an_unknown_format_writes_nothing() {
        let mut out = [0xAA; 64];
        decode(&[3, 2, 2], &mut out);
        assert!(out.iter().all(|&byte| byte == 0xAA));
    }

    #[test]
    fn an_empty_image_writes_nothing() {
        let mut out = [0xAA; 8];
        decode(&[0, 0, 3], &mut out);
        decode(&[1, 3, 0], &mut out);
        assert!(out.iter().all(|&byte| byte == 0xAA));
    }

    #[test]
    fn a_5551_tile_interpolates_each_channel_and_keeps_the_alpha_bit() {
        // Red 31 to red 0: a third and two thirds are 20 and 10 (the
        // quotient (0 - 31) / 3 truncates towards zero), plus the alpha bit.
        let mut data = header(0);
        data.extend_from_slice(&0xF800u16.to_be_bytes());
        data.extend_from_slice(&0x0001u16.to_be_bytes());
        // Pixels 0 to 3 pick entries 0 to 3, the rest entry 3.
        data.extend_from_slice(&0xFFFF_FFE4u32.to_be_bytes());
        let mut out = [0u8; 32];
        decode(&data, &mut out);
        let pixel = |n: usize| u16::from_be_bytes([out[n * 2], out[n * 2 + 1]]);
        assert_eq!(pixel(0), 0xF800);
        assert_eq!(pixel(1), 20 << 11 | 1);
        assert_eq!(pixel(2), 11 << 11 | 1);
        assert_eq!(pixel(3), 0x0001);
        assert!((4..16).all(|n| pixel(n) == 0x0001));
    }

    #[test]
    fn a_format_1_tile_has_the_first_red_endpoint_as_its_alpha() {
        // Red 0xF8 to 0, green and blue 0 at both ends: only red has an index
        // word. Interpolated red: (0 - 0xF8) / 3 = -82, so 0xF8 - 82 = 0xA6
        // and 0 + 82 = 0x52.
        let mut data = header(1);
        data.extend_from_slice(&0xF800u16.to_be_bytes());
        data.extend_from_slice(&0x0000u16.to_be_bytes());
        data.extend_from_slice(&0x0000_00E4u32.to_be_bytes());
        let mut out = [0u8; 64];
        decode(&data, &mut out);
        let pixel = |n: usize| [out[n * 4], out[n * 4 + 1], out[n * 4 + 2], out[n * 4 + 3]];
        assert_eq!(pixel(0), [0xF8, 0, 0, 0xF8]);
        assert_eq!(pixel(1), [0xA6, 0, 0, 0xF8]);
        assert_eq!(pixel(2), [0x52, 0, 0, 0xF8]);
        assert_eq!(pixel(3), [0, 0, 0, 0xF8]);
        assert_eq!(pixel(15), [0xF8, 0, 0, 0xF8]);
    }

    #[test]
    fn tiles_land_at_their_place_in_the_image() {
        // Two tiles across and one down, format 0, endpoints equal and all
        // indices 0: each tile is one colour.
        let mut data = vec![0, 2, 1];
        for color in [0x1234u16, 0x4321] {
            data.extend_from_slice(&color.to_be_bytes());
            data.extend_from_slice(&color.to_be_bytes());
            data.extend_from_slice(&0u32.to_be_bytes());
        }
        let mut out = [0u8; 8 * 4 * 2];
        decode(&data, &mut out);
        for y in 0..4 {
            for x in 0..8 {
                let at = (y * 8 + x) * 2;
                let expected = if x < 4 { 0x1234 } else { 0x4321 };
                assert_eq!(u16::from_be_bytes([out[at], out[at + 1]]), expected);
            }
        }
    }

    #[test]
    fn a_format_2_channel_with_equal_endpoints_has_no_index_word() {
        // All 20-bit endpoints zero, so no index words: one tile is 5 bytes.
        let mut data = header(2);
        data.extend_from_slice(&[0; 5]);
        let mut out = [0xAA; 64];
        decode(&data, &mut out);
        assert!(out.iter().all(|&byte| byte == 0));
    }

    #[test]
    fn a_format_2_tile_reads_its_endpoints_and_planes_in_order() {
        // Red 8 to 24, the other channels 0. The first endpoint is the low
        // 20 bits of the five bytes read little-endian (red in the low 5
        // bits of byte 0); the second is the number above bit 20, so its red
        // is 24 when bits 20 to 24 are 24: byte 2 = 0x80, byte 3 = 1.
        let mut data = header(2);
        data.extend_from_slice(&[8, 0, 0x80, 0x01, 0]);
        // Only red differs, so one index word follows: pixels 0 to 3 pick
        // entries 0 to 3.
        data.extend_from_slice(&0x0000_00E4u32.to_be_bytes());
        let mut out = [0u8; 64];
        decode(&data, &mut out);
        let red = |n: usize| out[n * 4];
        assert_eq!(red(0), 64);
        // (192 - 64) / 3 = 42: entry 1 is 64 + 42, entry 2 is 192 - 42.
        assert_eq!(red(1), 106);
        assert_eq!(red(2), 150);
        assert_eq!(red(3), 192);
        assert!((0..16).all(|n| out[n * 4 + 1] == 0 && out[n * 4 + 2] == 0 && out[n * 4 + 3] == 0));
    }

    #[test]
    #[should_panic]
    fn a_short_image_panics() {
        let mut out = [0u8; 64];
        decode(&[0, 1, 1, 0, 0], &mut out);
    }
}
