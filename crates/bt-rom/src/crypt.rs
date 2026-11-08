//! The key stream derived from the CIC exchange and the decryption of
//! encrypted assets.
//!
//! Ported from `overlays/gl/dbDll.c` (the `gldb` overlay): the key stream
//! `func_80800000_gldbDll`, the XOR `func_808000E8_gldbDll`, and the part of
//! the asset loader `gldbDll_entrypoint_0` that decrypts. The other two entry
//! points of that TU, which write anti-tamper bits into game flags, are in
//! [`crate::verify`].
//!
//! # How the original works
//!
//! The asset cache loads every asset of type 10 through `gldbDll_entrypoint_0`.
//! It reads the stored bytes from the ROM, XORs them with a 14-byte key that
//! repeats, and inflates the result with rarezip (`bt_rom::compression`). The
//! key comes from the CIC chip of the cartridge: the game sends the chip a
//! 16-byte challenge built from a 16-bit seed, and the response is the key
//! stream (14 of its 16 bytes). The seed is the asset number minus `0x955`.
//! The keys are derived when an asset is loaded and are never stored
//! (ARCHITECTURE §4.9, Q-9, R-1.3).
//!
//! # Shape of the port
//!
//! * [`cic_challenge`] builds the challenge from the seed, as the C does.
//! * [`CicLink`] is the exchange with the chip. On the console it is a PIF
//!   command under the SI bus lock (the hand-written unit `core1/1E35920`:
//!   `cic_send_challenge`, `cic_read_response`, `func_8001E170`); the port has
//!   no bus, and the chip's answer is a function of the challenge
//!   alone, so [`Cic6105`] computes it. A test can supply another link.
//! * [`cic_response`] is `func_80800000_gldbDll`: challenge, exchange, response.
//! * [`xor_with_key_stream`] is `func_808000E8_gldbDll`.
//! * [`decrypt_asset`] is the part of `gldbDll_entrypoint_0` between the DMA
//!   and the inflate: the decryption and the size of the unpacked asset. The
//!   rest of the function reads the stored bytes from the ROM (the size from
//!   the asset table, `func_800D5DB8`, rounded up to an even number; the ROM
//!   offset, `func_800D5A6C`; `rom_dma_read`), inflates into a block of the
//!   returned size (`func_8001C2AC`) and frees the temporary buffer. Those
//!   are the asset table, the decompressor and the heap, which are other
//!   modules (`bt_rom::tables`, `bt_rom::compression`) or Rust ownership
//!   (D-20); the loader that is written on top of them calls [`decrypt_asset`]
//!   with the bytes it read. The oracle test plays that loader.
//!
//! # Equivalence decisions
//!
//! * **The SI lock and the message queue disappear.** The original takes the
//!   queue of the SI bus (`func_80016928`), locks the bus (`func_80016934(5)`),
//!   waits twice on the queue and unlocks. They only order the access to the
//!   shared bus (`bt_platform::os`); [`CicLink::exchange`] stands for the whole
//!   exchange.
//! * **The response is 16 bytes, the key 14.** `func_808000E8_gldbDll` hands
//!   `func_80800000_gldbDll` an array of 14 bytes, and the copy writes 16, two
//!   bytes beyond it. They land in the padding of the stack frame (the frame
//!   has no other local there), so the overflow does nothing. [`cic_response`]
//!   returns all 16 bytes, and the key is the first 14 (category G, latent,
//!   no effect).
//! * **The odd bytes of the challenge are zero.** The C stores
//!   `word & 0xFF00` in a `u8`, which is always 0 (`>> 8` was probably meant).
//!   The chip's response in the real game depends on this, so the port keeps
//!   it (category G; the keys derived from it decrypt every type-10 asset of
//!   the ROM, see the test `every_type_10_asset_of_the_rom_inflates`).
//! * **The signed shifts of the seed.** `(seed >> i) | (seed << (16 - i))` is
//!   computed on `s32` and the result truncated to `u16`; the port does the
//!   same arithmetic on `i32`, so a negative seed gives the same challenge.
//! * **`size` may be zero or negative:** the loop then does not run, as in
//!   the C. A `size` larger than the buffer is a panic here; the original
//!   would write beyond the buffer, and the loader passes the size of the
//!   block it allocated.
//! * **The seed arithmetic wraps.** `asset_id - 0x955` is computed as the
//!   original's `s32` does.
//!
//! # The CIC chip (A)
//!
//! [`Cic6105`] is the public challenge/response algorithm of the CIC-NUS-6105
//! chip (the one in the retail cartridges that use the x105 family): two
//! 16-nibble tables, which belong to the algorithm of the chip and are not
//! game data (R-1.1, R-1.10; the case is listed as a decision of the author in
//! the report). The oracle cannot run it, because the original reaches the
//! chip through hardware registers; the evidence is the acceptance test of
//! Q-9: with these keys every type-10 asset of the developer's ROM decrypts to
//! a stream that inflates without error and to the size its header gives.
//!
//! # Findings
//!
//! See `reports/porting/bt_rom/crypt.md`.

/// Bytes of the challenge buffer the game sends to the CIC.
pub const CHALLENGE_LEN: usize = 16;

/// Bytes of the response the game reads back (the PIF block's last 16 bytes).
pub const RESPONSE_LEN: usize = 16;

/// Bytes of the repeating key: the first of the response.
pub const KEY_LEN: usize = 14;

/// The asset number minus this is the seed of the key of an encrypted asset.
pub const ASSET_SEED_BASE: i32 = 0x955;

/// The exchange with the CIC: sends a challenge, returns the response.
pub trait CicLink {
    /// One challenge, one response.
    fn exchange(&mut self, challenge: &[u8; CHALLENGE_LEN]) -> [u8; RESPONSE_LEN];
}

/// The challenge that the game sends for a seed (the first half of
/// `func_80800000_gldbDll`): seven rotations of the 16-bit seed in the
/// even bytes, the odd bytes zero, then the fixed bytes 0 and 2.
pub fn cic_challenge(seed: i32) -> [u8; CHALLENGE_LEN] {
    let mut challenge = [0u8; CHALLENGE_LEN];
    for i in (0..14).step_by(2) {
        let word = ((seed >> i) | (seed << (16 - i))) as u16;
        challenge[i] = word as u8;
        // The C stores `word & 0xFF00` in a byte: always 0.
        challenge[i + 1] = (word & 0xFF00) as u8;
    }
    challenge[14] = 0;
    challenge[15] = 2;
    challenge
}

/// The key stream for a seed: the CIC's response to [`cic_challenge`]
/// (`func_80800000_gldbDll`). The key is its first [`KEY_LEN`] bytes.
#[doc(alias = "func_80800000_gldbDll")]
pub fn cic_response(link: &mut impl CicLink, seed: i32) -> [u8; RESPONSE_LEN] {
    let challenge = cic_challenge(seed);
    link.exchange(&challenge)
}

/// XORs the first `size` bytes of `buf` with the key stream of `seed`
/// (`func_808000E8_gldbDll`); the key repeats every [`KEY_LEN`] bytes. The
/// same call decrypts and encrypts.
///
/// # Panics
///
/// If `size` is larger than `buf`.
#[doc(alias = "func_808000E8_gldbDll")]
pub fn xor_with_key_stream(link: &mut impl CicLink, buf: &mut [u8], seed: i32, size: i32) {
    let response = cic_response(link, seed);
    let key = &response[..KEY_LEN];
    let count = usize::try_from(size).unwrap_or(0);
    for (i, byte) in buf[..count].iter_mut().enumerate() {
        *byte ^= key[i % KEY_LEN];
    }
}

/// Decrypts a stored asset of type 10 and returns the size of the unpacked
/// asset (the decrypting part of `gldbDll_entrypoint_0`).
///
/// `stored` is what the loader read from the ROM: the stored size of the
/// asset rounded up to an even number of bytes, as the original reads it.
/// `size` is the stored size from the asset table, before the rounding; only
/// those bytes are decrypted. The first four bytes of the decrypted data are a
/// big-endian word whose upper 16 bits, times 16, are the size of the
/// unpacked asset; the rest is the compressed stream for
/// `bt_rom::compression`. Computed on `i32` as the C does: a header of
/// `0x8000` or more in the upper half gives a negative size.
///
/// # Panics
///
/// If `stored` has fewer than four bytes or fewer than `size`.
#[doc(alias = "gldbDll_entrypoint_0")]
#[doc(alias = "_gldbDll_entrypoint_0")]
pub fn decrypt_asset(link: &mut impl CicLink, asset_id: i32, stored: &mut [u8], size: i32) -> i32 {
    xor_with_key_stream(link, stored, asset_id.wrapping_sub(ASSET_SEED_BASE), size);
    let header = i32::from_be_bytes([stored[0], stored[1], stored[2], stored[3]]);
    (header >> 16) * 0x10
}

/// The two tables of the CIC-NUS-6105 algorithm: one is used until the
/// state moves to the other and back.
#[rustfmt::skip]
const TABLE_0: [u8; 16] = [4, 7, 10, 7, 14, 5, 14, 1, 12, 15, 8, 15, 6, 3, 6, 9]; // lint: allow(data-literal) table of the chip's public algorithm, not game data
#[rustfmt::skip]
const TABLE_1: [u8; 16] = [4, 1, 10, 7, 14, 5, 14, 1, 12, 9, 8, 5, 6, 3, 12, 9]; // lint: allow(data-literal) table of the chip's public algorithm, not game data

/// The CIC-NUS-6105 chip: the response is computed from the challenge by the
/// chip's public algorithm, nibble by nibble.
#[derive(Debug, Clone, Copy, Default)]
pub struct Cic6105;

impl Cic6105 {
    /// The algorithm on nibbles: `challenge` and the result have the same
    /// length.
    fn respond_nibbles(challenge: &[u8]) -> Vec<u8> {
        let mut response = Vec::with_capacity(challenge.len());
        let mut key = 0xBu8;
        let mut table_1 = false;
        for &nibble in challenge {
            let out = (key + 5 * nibble) & 0xF;
            response.push(out);
            key = if table_1 { TABLE_1 } else { TABLE_0 }[usize::from(out)];
            let negative = (out >> 3) & 1 == 1;
            let magnitude = (if negative { !out } else { out }) & 0x7;
            let mut next_1 = if magnitude % 3 == 1 {
                negative
            } else {
                !negative
            };
            if table_1 && (out == 0x1 || out == 0x9) {
                next_1 = true;
            }
            if table_1 && (out == 0xB || out == 0xE) {
                next_1 = false;
            }
            table_1 = next_1;
        }
        response
    }
}

impl CicLink for Cic6105 {
    /// The chip works on the first 15 bytes of the block as 30 nibbles, high
    /// nibble first, and answers in the same layout; the last byte of the
    /// response is 0.
    fn exchange(&mut self, challenge: &[u8; CHALLENGE_LEN]) -> [u8; RESPONSE_LEN] {
        let nibbles: Vec<u8> = challenge[..15]
            .iter()
            .flat_map(|b| [b >> 4, b & 0xF])
            .collect();
        let answer = Cic6105::respond_nibbles(&nibbles);
        let mut response = [0u8; RESPONSE_LEN];
        for (i, byte) in response[..15].iter_mut().enumerate() {
            *byte = (answer[2 * i] << 4) | answer[2 * i + 1];
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A link that answers with its challenge: the key stream is then the
    /// challenge itself.
    struct Echo;

    impl CicLink for Echo {
        fn exchange(&mut self, challenge: &[u8; CHALLENGE_LEN]) -> [u8; RESPONSE_LEN] {
            *challenge
        }
    }

    #[test]
    fn the_challenge_rotates_the_seed() {
        let challenge = cic_challenge(0x1234);
        // Even bytes: the low byte of the seed rotated right by 0, 2, .. 12 in 16 bits.
        for (k, i) in (0..14).step_by(2).enumerate() {
            let rotated = (0x1234u32 >> (2 * k)) | (0x1234u32 << (16 - 2 * k));
            assert_eq!(challenge[i], rotated as u8);
            assert_eq!(challenge[i + 1], 0, "odd bytes stay zero");
        }
        assert_eq!(challenge[14], 0);
        assert_eq!(challenge[15], 2);
    }

    #[test]
    fn the_challenge_of_a_negative_seed() {
        // `seed >> i` is arithmetic on s32, so the sign fills the high bits.
        let challenge = cic_challenge(-1);
        assert_eq!(challenge[..14], [0xFF, 0].repeat(7)[..]);
        assert_eq!(cic_challenge(i32::MIN)[0], 0);
    }

    #[test]
    fn the_key_repeats_every_14_bytes() {
        let mut buf = [0u8; 30];
        xor_with_key_stream(&mut Echo, &mut buf, 5, 30);
        let key = cic_challenge(5);
        for (i, byte) in buf.iter().enumerate() {
            assert_eq!(*byte, key[i % 14]);
        }
        // The same call restores the buffer.
        xor_with_key_stream(&mut Echo, &mut buf, 5, 30);
        assert_eq!(buf, [0u8; 30]);
    }

    #[test]
    fn only_size_bytes_are_decrypted() {
        let mut buf = [0u8; 10];
        xor_with_key_stream(&mut Echo, &mut buf, 1, 4);
        assert!(buf[4..].iter().all(|b| *b == 0));
        xor_with_key_stream(&mut Echo, &mut buf, 1, 0);
        let before = buf;
        xor_with_key_stream(&mut Echo, &mut buf, 1, -3);
        assert_eq!(buf, before, "a negative size decrypts nothing");
        assert_eq!(buf[4..], [0u8; 6]);
    }

    #[test]
    fn the_asset_header_gives_the_unpacked_size() {
        // The data is the key stream XOR the stored bytes: choose stored
        // bytes so that the header comes out as 0x0054_xxxx.
        let seed_id = 0x955 + 7;
        let key = cic_challenge(7);
        let mut stored = [0u8; 8];
        stored[..4].copy_from_slice(&[key[0], key[1] ^ 0x54, key[2], key[3]]);
        let size = decrypt_asset(&mut Echo, seed_id, &mut stored, 8);
        assert_eq!(size, 0x54 * 16);
        // Only `size` bytes are decrypted: the header word is read from the result.
        let mut stored = [0u8; 8];
        stored[..4].copy_from_slice(&[0x80, 0, 0, 0]);
        let size = decrypt_asset(&mut Echo, seed_id, &mut stored, 0);
        assert_eq!(size, -0x8000 * 16, "a header of 0x8000 or more is negative");
    }

    #[test]
    fn the_chip_answers_in_the_block_layout() {
        let response = Cic6105.exchange(&cic_challenge(160));
        assert_eq!(response[15], 0);
        // The same challenge always gets the same answer, another one another.
        assert_eq!(response, Cic6105.exchange(&cic_challenge(160)));
        assert_ne!(response, Cic6105.exchange(&cic_challenge(161)));
    }
}
