# Porting report: bt_rom::crypt (worker w7, wave 1b)

From `overlays/gl/dbDll.c`: the key stream `func_80800000_gldbDll`, the XOR
`func_808000E8_gldbDll` and the decrypting part of the asset loader
`gldbDll_entrypoint_0`. Decomp `dd255b2`. The two flag entry points of the
same TU are in `bt_rom::verify`.

Module: `crates/bt-rom/src/crypt.rs`. Specification:
`verification/specs/bt_rom/crypt.toml` (overlay `gldbDll`). Adapter and test in
the runner repository: `port_tests/src/crypt.rs`, `port_tests/tests/crypt.rs`.
Acceptance test against the developer's ROM (skipped without `BT_ROM`):
`crates/bt-rom/tests/crypt_rom.rs`.

## Functions

| Original | Rust | Cases (oracle) | Traps | Mismatches |
|---|---|---|---|---|
| `func_80800000_gldbDll` | `cic_challenge` + `cic_response` | 500 | 0 | 0 |
| `func_808000E8_gldbDll` | `xor_with_key_stream` | 500 | 0 | 0 |
| `gldbDll_entrypoint_0` | `decrypt_asset` (odd stored size 37) | 500 | 0 | 0 |
| `gldbDll_entrypoint_0` | `decrypt_asset` (even stored size 64) | 500 | 0 | 0 |

The rest of `gldbDll_entrypoint_0` is not in this module (see below).

## How the oracle sees the CIC

The original reaches the CIC chip through SI registers, which the runner
cannot run, and the chip's answer is not computed by the original at all. The
specification lets the hand-written functions `cic_send_challenge` and
`func_8001E170` run for real: they only copy bytes between the 16-byte
challenge and a 0x40-byte buffer, `D_8007D850`, and set `__osContLastCmd`. Their
libultra calls (`__osSiGetAccess`, `osWritebackDCache`, `__osSiRawStartDma`,
`__osSiRelAccess`), `cic_read_response`, `osRecvMesg` and the SI lock
(`func_80016928`, `func_80016934`) are stubs. As `cic_read_response` writes
nothing, the buffer keeps the challenge and the original's "response" is the
challenge. So the oracle compares the challenge bit for bit (response array,
buffer, the XORed data), the stub calls in order, and the state. The adapter's
`PifLink` plays the exchange: it does to the buffer what `cic_send_challenge`
does and logs the same calls. That is a Rust model of the hand-written unit
inside the test, not part of the port.

For `gldbDll_entrypoint_0` the adapter plays the loader (stored size,
rounding up to even, heap blocks, the ROM read and the inflate as logged
stubs and heap records); the port is `decrypt_asset`. Comparing the heap
records compares the decrypted bytes (the key stream XORed onto the zeroed
block, 37 of 38 bytes in the odd case) and the size of the output block, which
the header word gives.

## Findings: bt_rom::crypt

- **[E]** The SI lock, the message queue and the two waits disappear
  (`bt_platform::os`); `CicLink::exchange` is the whole exchange. The chip's
  answer is a function of the challenge alone, so the port computes it:
  `Cic6105`.
- **[E]** `gldbDll_entrypoint_0` is split: `decrypt_asset` (decryption and the
  unpacked size from the header) is here; the stored size from the asset table
  (`func_800D5DB8`), the ROM offset (`func_800D5A6C`), `rom_dma_read`, the
  inflate (`func_8001C2AC`) and the heap blocks belong to `bt_rom::tables`,
  `bt_rom::compression` and Rust ownership, and are written by the asset
  cache that calls `decrypt_asset` with the bytes it read (rounded up to
  even, as the original reads them). The common entry point for tests is the
  original `gldbDll_entrypoint_0` against `decrypt_asset` with a loader in the
  adapter (guide §6.8). No `deferred.toml` entry: the function counts as
  ported; the mapping note says what remains.
- **[A / acceptance test of Q-9]** With the keys of `Cic6105` all 235 type-10
  assets of the user's ROM (table ids between 2549 and 2814) decrypt, and
  their stream inflates without error (a small RFC 1951 inflate in the test)
  to within 16 bytes below the size the header gives (the header holds the size
  in 16-byte units). The stream starts two bytes into the decrypted data,
  after the 16-bit size word. A wrong seed (the neighbouring asset's) does not
  inflate. The oracle cannot compare the chip algorithm; this is its evidence.
- **[Q]** `Cic6105` is the public CIC-NUS-6105 challenge/response algorithm of
  the chip in the cartridge, as emulators implement it: two tables of 16
  nibbles and a small state machine. The tables are not game data and not
  initialised data of the original, so R-1.10 and R-1.10a do not decide
  this case; the author should confirm that writing them as code is right
  (ARCHITECTURE Q-9 says the response is reproduced in Rust). The lines carry
  `lint: allow(data-literal)`.
- **[G, reproduced]** `func_80800000_gldbDll`: `challenge[i + 1] = word & 0xFF00`
  stores into a `u8` and is always 0 (a shift by 8 was probably meant). The
  oracle compares the challenge with the original's, so the port reproduces it;
  the chip is sent exactly this challenge on the console.
- **[G, latent, no effect]** `func_808000E8_gldbDll`: the key is `u8[14]`, but
  `func_80800000_gldbDll` copies a 16-byte response into it (`func_8001E170`
  copies 16 bytes). The two extra bytes fall into the padding of the frame
  (checked in the disassembly: the frame has no local at that offset). The port
  returns the 16 bytes and uses the first 14.
- **[D]** The name `func_80800000_gldbDll` hides that it is the CIC key stream;
  the port calls it `cic_response`. The mapping's remark that the entry
  point 0 is "asm-only" is out of date: the C exists.
- **[A]** In the spec, `size` stays within the buffer and the seeds within
  small non-negative asset numbers: the loader passes the size of the block it
  allocated, and the asset numbers of type 10 are 2549 to 2814. Negative and
  large seeds and negative sizes are covered for `cic_response` and by unit
  tests.
- **[A / runner limit]** For the even-size entry the seed 0 is left out: its
  header is 0, so the output block has size 0 and lies directly behind the
  64-byte data block. The runner then normalises its address as the end
  pointer of the data block, a pointer-tokenising limit (a zero-size
  allocation next to another one), not a difference of the port.
- **[A]** The heap of the runner is 256 KB, which limits the output block
  (the header's first byte times 4096): the asset numbers of the spec stay
  within seeds 0 to 40.

## Decisions to check

1. `Cic6105` and its two tables (R-1.1/R-1.10), see above.
2. `gldbDll_entrypoint_0` counts as ported with `decrypt_asset` (the loader is
   the asset cache's); the alternative is a `deferred.toml` entry for the
   loader, which the checker refuses while the function carries an alias.
3. `decrypt_asset` takes a `CicLink`, so a caller can supply the exchange
   (`Cic6105` in the game).

## Mutation check

Same script and method as in the report of `bt_rom::verify`. 54 changes in
`crypt.rs`:

- the challenge: the loop range (12, 16), the step, the rotation (or to xor,
  width 15 and 17, direction, an 8-bit word, an unsigned seed), the even and
  odd bytes (high byte, a one), bytes 14 and 15;
- the key and the XOR: `KEY_LEN` 13 and 15, the slice offset, the index,
  `^=` to `|=` and `=`, a negative size, the first byte skipped;
- the asset: the seed base, the sign of the subtraction, the size factor and
  shift (also unsigned), the byte order and offset of the header, decrypting
  from byte 1;
- `Cic6105`: the start key, the factor 5, the mask, every table entry that
  was tried (first, middle, last of both), the tables swapped, the sign bit,
  the magnitude branch and mask, the modulo test and its inverse, the four
  special cases, the input and output length, both nibble orders.

Result: 25 caught by the oracle (the challenge, the XOR, the asset); 25 by
the port's tests (the changes of the chip algorithm by the ROM test
`every_type_10_asset_of_the_rom_inflates` or, for the input length, by a unit
test; the signed header, and the negative size, by unit tests); 4 survive
and are equivalent:

- `challenge range 16`: the extra loop pass writes the bytes 14 and 15,
  which are overwritten right after;
- `word truncated to 8 bits` and `seed shifted unsigned`: the even byte is the
  low byte of the word and the odd byte is always 0, and the fill bits of an
  arithmetic shift lie above bit 16, so neither changes the challenge;
- `chip output length` (the answer's byte 14 left 0): the key uses 14 bytes
  and nothing reads byte 14 of the response, so it cannot be observed (nor
  verified: the original never sees the chip's code).

One real gap was closed: a negative `size` was not asserted (the test now
checks the whole buffer).
