//! `subsystems::progress::save_checksum`: the checksum at the end of every EEPROM block (TU `gl/crc.c`, and `func_801168AC` of the hand
//! assembly `core2/1EF0140`, wave 4d unit `l4/saves`).
//!
//! The checksum is an 8-byte value in the last eight bytes of a block (two big-endian words). It is computed over the bytes before
//! them: a forward pass and a backward pass over one 64-bit state, each byte added to the state shifted left by `shift & 0xF` (the
//! shift grows by 7 per byte in the forward pass and by 3 per byte in the backward pass, continuing from the forward pass's end),
//! after which [`step`] mixes the state and its low word is folded (xor) into that pass's word. The bytes are the save format, so
//! the arithmetic is bit-exact and every operation is a wrapping one.
//!
//! Ported here: all four originals.
//! - `func_801168AC` → [`step`] (the hand assembly: 64-bit shifts, no other state).
//! - `func_80800000_glcrc` → [`checksum`].
//! - `glcrc_entrypoint_0` → [`write_checksum`] (the original also returns the first word; its callers ignore it, so the port
//!   returns nothing).
//! - `glcrc_entrypoint_1` → [`checksum_matches`] (the original answers 0 or the fixed non-zero code 0x6E382; its caller tests
//!   non-zero).
//!
//! Where the original's globals went: there are none; the seed is a code constant of `func_80800000_glcrc`.
//!
//! Equivalence decisions:
//! - **Blocks shorter than 8 bytes** have no checksum field: the original forms pointers before the block and loops over them; the
//!   port panics ("save block shorter than its checksum"). Every caller passes a whole slot (0x1C0) or settings copy (0x80).

/// The state's seed (a code constant of `func_80800000_glcrc`).
const SEED: u64 = 0x8F80_9F47_3108_B3C1;

/// The bytes of the checksum at the end of a block.
const CHECKSUM_LEN: usize = 8;

/// One step of the hash: mixes the 64-bit state in place and answers its low 32 bits (`func_801168AC`).
///
/// The new state is the state's lowest bit moved to bit 32, joined with bits 1 to 32 of the state, xor the state's low 20 bits
/// moved up by 12; then its bits 20 to 31 are xored into its low 12 bits.
#[doc(alias = "func_801168AC")]
pub fn step(state: &mut u64) -> u32 {
    let old = *state;
    let mut new = ((old & 1) << 32 | (old >> 1) & 0xFFFF_FFFF) ^ ((old & 0xF_FFFF) << 12);
    new ^= (new >> 20) & 0xFFF;
    *state = new;
    new as u32
}

/// The two words of a block's checksum: the forward and the backward hash over `bytes` (the block without its last 8 bytes).
#[doc(alias = "func_80800000_glcrc")]
pub fn checksum(bytes: &[u8]) -> [u32; 2] {
    let mut state = SEED;
    let mut shift = 0u32;
    let mut forward = 0u32;
    let mut backward = 0u32;
    for &byte in bytes {
        state = state.wrapping_add(u64::from(byte) << (shift & 0xF));
        forward ^= step(&mut state);
        shift += 7;
    }
    for &byte in bytes.iter().rev() {
        state = state.wrapping_add(u64::from(byte) << (shift & 0xF));
        backward ^= step(&mut state);
        shift += 3;
    }
    [forward, backward]
}

/// The bytes a block's checksum covers and the place of the checksum.
///
/// # Panics
///
/// "save block shorter than its checksum" for a block of fewer than 8 bytes.
fn split(block_len: usize) -> usize {
    block_len
        .checked_sub(CHECKSUM_LEN)
        .expect("save block shorter than its checksum")
}

/// Writes the checksum of `block` into its last 8 bytes (`glcrc_entrypoint_0`).
///
/// # Panics
///
/// "save block shorter than its checksum" for a block of fewer than 8 bytes.
#[doc(alias = "glcrc_entrypoint_0")]
pub fn write_checksum(block: &mut [u8]) {
    let end = split(block.len());
    let [forward, backward] = checksum(&block[..end]);
    block[end..end + 4].copy_from_slice(&forward.to_be_bytes());
    block[end + 4..].copy_from_slice(&backward.to_be_bytes());
}

/// Whether the last 8 bytes of `block` are its checksum (`glcrc_entrypoint_1`).
///
/// # Panics
///
/// "save block shorter than its checksum" for a block of fewer than 8 bytes.
#[doc(alias = "glcrc_entrypoint_1")]
pub fn checksum_matches(block: &[u8]) -> bool {
    let end = split(block.len());
    let [forward, backward] = checksum(&block[..end]);
    block[end..end + 4] == forward.to_be_bytes() && block[end + 4..] == backward.to_be_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_of_the_state_one_moves_its_bits() {
        // Worked by hand: bit 0 goes to bit 32, the low 20 bits move up by 12; the fold of bits 20 to 31 adds nothing here.
        let mut state = 1u64;
        assert_eq!(step(&mut state), 0x1000);
        assert_eq!(state, 0x1_0000_1000);
    }

    #[test]
    fn a_step_folds_bits_20_to_31_into_the_low_bits() {
        // Worked by hand for the state 0x2_0000: bit 1 of the shifted state gives 0x1_0000, the low 20 bits moved up by 12 give
        // 0x2000_0000; bits 20 to 31 of their xor (0x200) are then xored into its low 12 bits.
        let mut state = 0x2_0000u64;
        assert_eq!(step(&mut state), 0x2001_0200);
        assert_eq!(state, 0x2001_0200);
    }

    /// The checksums of the original's own machine code (`func_80800000_glcrc` and `func_801168AC`, run in a small MIPS
    /// interpreter over the compiled overlay: the oracle runner cannot execute the 64-bit shifts of the step).
    #[test]
    fn the_checksum_equals_the_originals_machine_code() {
        let ascending: Vec<u8> = (0..100).collect();
        let pattern_78: Vec<u8> = (0..0x78u32).map(|i| (i * 7 + 3) as u8).collect();
        let pattern_1b8: Vec<u8> = (0..0x1B8u32).map(|i| (i * 31 + 5) as u8).collect();
        let cases: [(&[u8], [u32; 2]); 8] = [
            (&[], [0, 0]),
            (&[0], [0x13B8_48DB, 0x0D51_94B8]),
            (&[0; 8], [0xBF74_9AEA, 0xAB7F_84AD]),
            (&[1, 2, 3, 4, 5, 6, 7, 8], [0xDBEA_21A7, 0xF41A_E334]),
            (&ascending, [0x47B4_6900, 0x53F6_76BF]),
            (&pattern_78, [0x9EBD_DE0C, 0x7C7E_FB8D]),
            (&[0xFF; 0x1B8], [0x1EEB_1F32, 0x813C_86DB]),
            (&pattern_1b8, [0xF92B_5CD4, 0x6E02_165E]),
        ];
        for (bytes, expected) in cases {
            assert_eq!(checksum(bytes), expected, "{} bytes", bytes.len());
        }
    }

    #[test]
    fn a_written_checksum_matches() {
        let mut block = [0u8; 0x80];
        for (i, byte) in block.iter_mut().enumerate().take(0x78) {
            *byte = (i * 7 + 3) as u8;
        }
        write_checksum(&mut block);
        assert!(checksum_matches(&block));
        assert_eq!(
            block[0x78..],
            [
                checksum(&block[..0x78])[0].to_be_bytes(),
                checksum(&block[..0x78])[1].to_be_bytes()
            ]
            .concat()[..]
        );
    }

    #[test]
    fn any_changed_byte_breaks_the_checksum() {
        let mut block = [0x5Au8; 0x40];
        write_checksum(&mut block);
        for at in 0..block.len() {
            let mut broken = block;
            broken[at] ^= 1;
            assert!(!checksum_matches(&broken), "byte {at}");
        }
    }

    #[test]
    fn the_hash_depends_on_the_order_of_the_bytes() {
        assert_ne!(checksum(&[1, 2, 3]), checksum(&[3, 2, 1]));
    }

    #[test]
    #[should_panic(expected = "save block shorter than its checksum")]
    fn a_block_without_room_for_the_checksum_panics() {
        checksum_matches(&[0; 7]);
    }
}
