//! Acceptance test of `bt_rom::crypt` against the developer's ROM (Q-9, R-1.6):
//! the type-10 assets of the supported ROM, decrypted with the keys that
//! [`Cic6105`] derives, inflate without error and to the size their header
//! gives. Skipped without a ROM: set `BT_ROM` to the path of the NTSC-U ROM
//! (a `.z64` file). Nothing of the ROM is written anywhere.

use bt_rom::crypt::{Cic6105, decrypt_asset};

/// Where the asset table starts in the supported ROM, how many assets it has,
/// and where the data of asset 0 lies (offsets of the layout, R-1.1).
const TABLE_OFFSET: usize = 0x5188;
const ASSET_COUNT: usize = 0x3666;
const DATA_BASE: usize = 0x5180 + 0xD9A4;

/// The type of an asset is the low four bits of its table word; the offset is
/// the upper 26 bits.
const TYPE_ENCRYPTED: u32 = 10;

fn rom() -> Option<Vec<u8>> {
    let path = std::env::var_os("BT_ROM")?;
    Some(std::fs::read(path).expect("BT_ROM is not readable"))
}

fn table_word(rom: &[u8], index: usize) -> u32 {
    let at = TABLE_OFFSET + 4 * index;
    u32::from_be_bytes([rom[at], rom[at + 1], rom[at + 2], rom[at + 3]])
}

// ---- a small inflate (RFC 1951), enough to judge a stream ------------------

struct Bits<'a> {
    data: &'a [u8],
    position: usize,
    bit: u32,
}

impl Bits<'_> {
    fn take(&mut self, count: u32) -> Result<u32, &'static str> {
        let mut value = 0;
        for shift in 0..count {
            let byte = *self.data.get(self.position).ok_or("out of input")?;
            value |= u32::from((byte >> self.bit) & 1) << shift;
            self.bit += 1;
            if self.bit == 8 {
                self.bit = 0;
                self.position += 1;
            }
        }
        Ok(value)
    }
}

struct Huffman {
    counts: [i32; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Huffman {
        let mut counts = [0i32; 16];
        for length in lengths {
            counts[usize::from(*length)] += 1;
        }
        let mut offsets = [0usize; 16];
        for i in 1..15 {
            offsets[i + 1] = offsets[i] + counts[i] as usize;
        }
        let mut symbols = vec![0u16; lengths.len()];
        for (symbol, length) in lengths.iter().enumerate() {
            if *length != 0 {
                symbols[offsets[usize::from(*length)]] = symbol as u16;
                offsets[usize::from(*length)] += 1;
            }
        }
        Huffman { counts, symbols }
    }

    fn decode(&self, bits: &mut Bits) -> Result<u16, &'static str> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for length in 1..16 {
            code |= bits.take(1)? as i32;
            let count = self.counts[length];
            if code - count < first {
                return Ok(self.symbols[(index + (code - first)) as usize]);
            }
            index += count;
            first += count;
            first <<= 1;
            code <<= 1;
        }
        Err("bad code")
    }
}

/// The number of bytes the stream inflates to.
fn inflate(data: &[u8]) -> Result<usize, &'static str> {
    // Base values and extra bits of the length and distance codes (RFC 1951 §3.2.5).
    let mut length_base = [0u16; 29];
    let mut length_extra = [0u8; 29];
    let mut base = 3;
    for i in 0..28 {
        length_extra[i] = if i < 8 { 0 } else { (i as u8 - 4) / 4 };
        length_base[i] = base;
        base += 1 << length_extra[i];
    }
    length_base[28] = 258;
    let mut distance_base = [0u16; 30];
    let mut distance_extra = [0u8; 30];
    let mut base = 1u32;
    for i in 0..30 {
        distance_extra[i] = if i < 4 { 0 } else { (i as u8 - 2) / 2 };
        distance_base[i] = base as u16;
        base += 1 << distance_extra[i];
    }

    let mut bits = Bits {
        data,
        position: 0,
        bit: 0,
    };
    let mut output: Vec<u8> = Vec::new();
    loop {
        let last = bits.take(1)? == 1;
        match bits.take(2)? {
            0 => {
                if bits.bit != 0 {
                    bits.bit = 0;
                    bits.position += 1;
                }
                let at = bits.position;
                let header = data.get(at..at + 4).ok_or("short stored block")?;
                let length = usize::from(u16::from_le_bytes([header[0], header[1]]));
                let complement = u16::from_le_bytes([header[2], header[3]]);
                if complement != !(length as u16) {
                    return Err("stored block length");
                }
                data.get(at + 4..at + 4 + length)
                    .ok_or("short stored block")?;
                output.extend(std::iter::repeat_n(0, length));
                bits.position = at + 4 + length;
            }
            kind @ (1 | 2) => {
                let (literals, distances) = if kind == 1 {
                    let mut lengths = [8u8; 288];
                    lengths[144..256].fill(9);
                    lengths[256..280].fill(7);
                    (Huffman::new(&lengths), Huffman::new(&[5u8; 30]))
                } else {
                    let literal_count = bits.take(5)? as usize + 257;
                    let distance_count = bits.take(5)? as usize + 1;
                    let code_length_count = bits.take(4)? as usize + 4;
                    #[rustfmt::skip]
                    let order: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15]; // lint: allow(data-literal) RFC 1951 order of the code length codes
                    let mut code_lengths = [0u8; 19];
                    for slot in order.iter().take(code_length_count) {
                        code_lengths[*slot] = bits.take(3)? as u8;
                    }
                    let code_length_code = Huffman::new(&code_lengths);
                    let mut lengths = vec![0u8; literal_count + distance_count];
                    let mut at = 0;
                    while at < lengths.len() {
                        let symbol = code_length_code.decode(&mut bits)?;
                        if symbol < 16 {
                            lengths[at] = symbol as u8;
                            at += 1;
                        } else {
                            let (value, repeat) = match symbol {
                                16 => (
                                    *lengths.get(at.wrapping_sub(1)).ok_or("repeat of nothing")?,
                                    3 + bits.take(2)?,
                                ),
                                17 => (0, 3 + bits.take(3)?),
                                _ => (0, 11 + bits.take(7)?),
                            };
                            for _ in 0..repeat {
                                *lengths.get_mut(at).ok_or("too many lengths")? = value;
                                at += 1;
                            }
                        }
                    }
                    (
                        Huffman::new(&lengths[..literal_count]),
                        Huffman::new(&lengths[literal_count..]),
                    )
                };
                loop {
                    let symbol = literals.decode(&mut bits)?;
                    match symbol {
                        0..=255 => output.push(symbol as u8),
                        256 => break,
                        _ => {
                            let index = usize::from(symbol) - 257;
                            if index >= 29 {
                                return Err("bad length symbol");
                            }
                            let length = usize::from(length_base[index])
                                + bits.take(u32::from(length_extra[index]))? as usize;
                            let slot = usize::from(distances.decode(&mut bits)?);
                            if slot >= 30 {
                                return Err("bad distance symbol");
                            }
                            let distance = usize::from(distance_base[slot])
                                + bits.take(u32::from(distance_extra[slot]))? as usize;
                            if distance > output.len() {
                                return Err("distance too far back");
                            }
                            for _ in 0..length {
                                output.push(output[output.len() - distance]);
                            }
                        }
                    }
                }
            }
            _ => return Err("bad block type"),
        }
        if last {
            return Ok(output.len());
        }
    }
}

#[test]
fn every_type_10_asset_of_the_rom_inflates() {
    let Some(rom) = rom() else {
        eprintln!("skipped: BT_ROM is not set");
        return;
    };
    let mut cic = Cic6105;
    let mut found = 0;
    for id in 0..ASSET_COUNT {
        let word = table_word(&rom, id);
        if word & 0xF != TYPE_ENCRYPTED {
            continue;
        }
        let start = DATA_BASE + (word >> 6) as usize;
        let end = DATA_BASE + (table_word(&rom, id + 1) >> 6) as usize;
        let size = end - start;
        // The loader reads the size rounded up to even.
        let mut stored = rom[start..start + size + (size & 1)].to_vec();
        let unpacked = decrypt_asset(&mut cic, id as i32, &mut stored, size as i32);
        let output = inflate(&stored[2..]).unwrap_or_else(|e| panic!("asset {id}: {e}"));
        assert!(
            (unpacked - 16..=unpacked).contains(&(output as i32)),
            "asset {id}: header {unpacked}, inflated {output}"
        );
        found += 1;
    }
    assert!(found > 0, "the ROM has no type-10 assets");
    eprintln!("{found} type-10 assets decrypt and inflate");
}

#[test]
fn a_wrong_key_does_not_inflate() {
    let Some(rom) = rom() else {
        eprintln!("skipped: BT_ROM is not set");
        return;
    };
    // The inflate above is strict enough to notice a wrong key: the same
    // asset decrypted with the key of its neighbour fails.
    let id = (0..ASSET_COUNT)
        .find(|id| table_word(&rom, *id) & 0xF == TYPE_ENCRYPTED)
        .unwrap();
    let start = DATA_BASE + (table_word(&rom, id) >> 6) as usize;
    let size = DATA_BASE + (table_word(&rom, id + 1) >> 6) as usize - start;
    let mut stored = rom[start..start + size + (size & 1)].to_vec();
    decrypt_asset(&mut Cic6105, id as i32 + 1, &mut stored, size as i32);
    assert!(inflate(&stored[2..]).is_err());
}
