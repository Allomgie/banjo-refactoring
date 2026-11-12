//! Reading from the developer's ROM.
//!
//! Ported from the PI DMA helpers of `core1/1E2A0E0.c` (9 functions; the other
//! half of that TU, the audio manager, is `bt_platform::audio_backend`) and
//! from `func_800E8E70` of `core2/1EC2350.c`, the blocking read of the
//! instrument and wave cache. 10 functions: 7 ported, as five items of this
//! module, and 3 dropped (see below).
//!
//! # What the original does
//!
//! The game reads the cartridge through the PI bus (`osPiStartDma`). A read is
//! a cache writeback of the destination, one or more DMA transfers of at most
//! 128 KB, a wait on the PI message queue for each, and a cache invalidation of
//! the destination. The PI manager is created once at start-up. A second set of
//! handle and queue serves the audio cache; the asynchronous variants keep a
//! small stack of started reads.
//!
//! # Shape of the port
//!
//! The port has no PI bus (R-1.2, R-1.4, D-11). The ROM image that the user
//! supplies is read through a [`RomSource`], the trait that ARCHITECTURE §2
//! fixes for it, so that this crate stays free of file-system code. A read is a
//! copy of the bytes at an offset into a buffer.
//!
//! * [`RomSource::read`] is `rom_dma_read`. Two other functions are the same
//!   read and carry its aliases: `func_8001311C` is `rom_dma_read` with the
//!   size `0x1800`, and `func_800E8E70` is the same read with the choice
//!   between the two PI handles (`pool`) dropped, because the port has one
//!   ROM. They differ from `rom_dma_read` only in how they cut the transfer
//!   into DMA requests and in the priority of the request, which nothing in the
//!   port can see.
//! * [`RomImage`] is a ROM held in memory. The platform layer reads the file
//!   and hands the bytes over; a test hands over the ROM it reads from
//!   `BT_ROM`.
//! * [`AsyncRomReads`] is the asynchronous start and wait of the original
//!   (`func_80013224`, `func_800132BC`, `func_80013324`, `func_8001334C`).
//!
//! # Equivalence decisions
//!
//! * **The ROM is the cartridge image.** The offsets that the game gives
//!   `rom_dma_read` are offsets into the cartridge (the PI device address
//!   relative to the ROM), that is into the compressed ROM of the supported
//!   version (R-1.4), not the decompressed one that the decomp's build also
//!   makes. The image is big-endian (`.z64`). The platform loads the file
//!   and converts a `.v64` or `.n64` dump to that byte order when it loads
//!   it, so this crate only ever sees `.z64` (decided by the author,
//!   2026-11-08).
//! * **The 128 KB chunks disappear.** `rom_dma_read` cuts a read into
//!   transfers of `0x20000` bytes plus a last one for the remainder, which is
//!   issued even when it is empty. The cut is a limit of the PI manager. The
//!   bytes read are those of one contiguous range, so the port reads the range
//!   at once.
//! * **Cache writeback and invalidation disappear.** They keep the CPU cache
//!   and the RAM that the DMA writes consistent. A Rust slice has no such
//!   second copy. `osWritebackDCache` and `osInvalDCache` belong to the
//!   platform and the OS (`bt_platform::os`).
//! * **The PI queues and the manager disappear.** The message queue that each
//!   transfer waits on, the handle that names the device, and the creation of
//!   both. The three functions that only hand these out or create them are not
//!   ported:
//!
//!   | Original | What it is | Why it goes |
//!   |---|---|---|
//!   | `func_80012F60` | the address of the PI completion queue | no queue; its callers are `func_800E8E70` (a read, above) |
//!   | `func_80012F6C` | the address of the PI handle block | the same |
//!   | `func_800131C0` | creates the two queues and the PI manager (called once by the idle thread) | the manager is the platform |
//!
//!   Nothing in the port reads the queue or the handle, so the argument of
//!   ARCHITECTURE §5 and the guide (§6.6) applies: no other TU observes them
//!   (assumption A; the oracle compares the addresses of the queue and handle
//!   in the log of `func_800E8E70`, so the callers' use is checked).
//! * **Offsets are `u32`, sizes are slice lengths.** The original passes
//!   `s32`. A negative size or offset is not reachable (the callers pass asset
//!   sizes and table offsets); the port cannot express it.
//! * **A read beyond the image panics.** On the console the PI bus answers
//!   whatever the cartridge holds there. The callers read ranges of the
//!   supported ROM, so a range outside it is a bug of the caller (or an
//!   unsupported ROM).
//! * **The asynchronous reads complete at the start.** The original starts the
//!   DMA and the CPU goes on; the destination holds the data only after the
//!   wait. Between the two calls nothing reads the destination: the only
//!   caller, core2's hand-written loader (`core2/1EF0820`,
//!   [`crate::compression::load`]), decodes a half of its buffer only after it
//!   has waited for the read into it. A Rust function that borrows the buffer
//!   for the call cannot keep it, so [`AsyncRomReads::start`] reads at once. What the port keeps is the number of reads that were started and
//!   not waited for, because [`AsyncRomReads::finish_all`] loops on it.
//! * **The stack of started reads is not kept.** The original stores the
//!   destination and size of each started read (`D_800769CC`/`D_800769D0`) to
//!   invalidate the cache when it waits. That is the cache, above. The two
//!   arrays are one word apart in the bss, so the second started read
//!   overwrites the size of the first (category G, latent: the loader waits
//!   for each read before it starts the next, so at most one is pending, and
//!   the effect would be a wrong cache invalidation, which the port does not
//!   have).
//! * **The wait with nothing started.** The original blocks on the queue for
//!   a message that never comes: the thread hangs (category G, latent: the
//!   loader waits only for reads it started, unless a corrupt stream runs past
//!   its stored bytes, where the port's `load` stops with
//!   [`InflateError::Undefined`](crate::compression::InflateError)). The port
//!   has no queue, so [`AsyncRomReads::finish_one`] only
//!   moves the counter, which wraps below zero as the original's does.
//!
//! # Findings
//!
//! See `reports/porting/bt_rom/read.md`. The two bugs of the original that the
//! port does not have: `rom_dma_read` invalidates the cache from the advanced
//! pointer with the whole size (the chunk loop moves `vaddr`), and the
//! asynchronous wait invalidates the range of the newest started read although
//! the queue delivers the oldest completion first.

/// Where the ROM image comes from: the user's cartridge image, big-endian.
///
/// The platform layer implements it for the file it has read; [`RomImage`] is
/// the in-memory form. The functions of `bt_rom` that read the ROM take
/// `&impl RomSource`. `bt_assets` re-exports the trait, so that `bt_render`
/// and `bt_audio`, which may not use this crate (R-3.2), can pass a source
/// on to it (ARCHITECTURE D-26).
pub trait RomSource {
    /// Copies `dst.len()` bytes of the ROM, starting at `offset`, into `dst`.
    ///
    /// This is the blocking read of the original (`rom_dma_read`, 128 KB at a
    /// time on the console), the read of a fixed `0x1800` bytes
    /// (`func_8001311C`) and the read of the instrument cache on one of two PI
    /// handles (`func_800E8E70`). The offset is the cartridge offset the game
    /// passes as the device address.
    ///
    /// # Panics
    ///
    /// If the range is not inside the ROM.
    #[doc(alias = "rom_dma_read")]
    #[doc(alias = "func_8001311C")]
    #[doc(alias = "func_800E8E70")]
    fn read(&self, offset: u32, dst: &mut [u8]);

    /// The big-endian word at `offset` (the word read of the original,
    /// `rom_read_word`, a function of the hand-written unit `core1/1E35920`
    /// that reads one word from the PI bus).
    ///
    /// # Panics
    ///
    /// If the word is not inside the ROM.
    fn read_word(&self, offset: u32) -> u32 {
        let mut bytes = [0u8; 4];
        self.read(offset, &mut bytes);
        u32::from_be_bytes(bytes)
    }
}

/// A reference to a source is a source: a `&dyn RomSource` that a struct
/// holds can be passed on to the functions that take `&impl RomSource`
/// (the sequence player of `bt_audio` does, ARCHITECTURE D-26).
impl<R: RomSource + ?Sized> RomSource for &R {
    fn read(&self, offset: u32, dst: &mut [u8]) {
        (**self).read(offset, dst);
    }

    fn read_word(&self, offset: u32) -> u32 {
        (**self).read_word(offset)
    }
}

/// A ROM image in memory.
#[derive(Debug, Clone, Copy)]
pub struct RomImage<'a>(pub &'a [u8]);

impl RomSource for RomImage<'_> {
    fn read(&self, offset: u32, dst: &mut [u8]) {
        let start = offset as usize;
        let end = start
            .checked_add(dst.len())
            .filter(|end| *end <= self.0.len())
            .unwrap_or_else(|| {
                panic!(
                    "ROM range {offset:#x}..+{:#x} is outside the ROM image of {:#x} bytes",
                    dst.len(),
                    self.0.len()
                )
            });
        dst.copy_from_slice(&self.0[start..end]);
    }
}

/// The reads that were started and not yet waited for: the counter
/// `D_8003CC70` of the original, which the blocking reads also move up and
/// down around each transfer (a net change of zero, so they are not part of
/// this type).
///
/// The reads are done when they are started, see the module doc.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AsyncRomReads {
    pending: u32,
}

impl AsyncRomReads {
    /// A counter at zero, as the bss starts.
    pub fn new() -> AsyncRomReads {
        AsyncRomReads::default()
    }

    /// A counter with `pending` reads started: a state taken from elsewhere,
    /// as the oracle test takes it from the original's word. The game starts
    /// from [`AsyncRomReads::new`].
    pub fn with_pending(pending: u32) -> AsyncRomReads {
        AsyncRomReads { pending }
    }

    /// The number of reads started and not waited for. The original keeps it
    /// as an unsigned word and tests it as signed.
    pub fn pending(&self) -> u32 {
        self.pending
    }

    /// Starts a read of `dst.len()` bytes from `devaddr` (`func_80013224`).
    ///
    /// Called by core2's loader (`core2/1EF0820`, [`crate::compression::load`]).
    #[doc(alias = "func_80013224")]
    pub fn start(&mut self, rom: &impl RomSource, devaddr: u32, dst: &mut [u8]) {
        self.pending = self.pending.wrapping_add(1);
        rom.read(devaddr, dst);
    }

    /// Waits for one started read (`func_800132BC`).
    ///
    /// With nothing pending the original would wait for ever on the queue;
    /// here the counter wraps below zero.
    ///
    /// Called by core2's loader (`core2/1EF0820`, [`crate::compression::load`]).
    #[doc(alias = "func_800132BC")]
    pub fn finish_one(&mut self) {
        self.pending = self.pending.wrapping_sub(1);
    }

    /// Starts a read and waits for it (`func_80013324`).
    ///
    /// The original declares no parameters and calls the starting function
    /// through an unprototyped alias, so it passes on whatever its own caller
    /// left in the argument registers: the three arguments of
    /// [`start`](AsyncRomReads::start). Its only caller, core2's loader (`core2/1EF0820`, [`crate::compression::load`]),
    /// sets the three registers before the call, so the port gives them as
    /// parameters (category D).
    #[doc(alias = "func_80013324")]
    pub fn start_and_finish(&mut self, rom: &impl RomSource, devaddr: u32, dst: &mut [u8]) {
        self.start(rom, devaddr, dst);
        self.finish_one();
    }

    /// Waits for every started read (`func_8001334C`).
    ///
    /// Called by core2's loader (`core2/1EF0820`, [`crate::compression::load`]) after the last block.
    #[doc(alias = "func_8001334C")]
    pub fn finish_all(&mut self) {
        while (self.pending as i32) > 0 {
            self.finish_one();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image() -> Vec<u8> {
        (0..64u8).collect()
    }

    #[test]
    fn a_read_copies_the_range() {
        let bytes = image();
        let rom = RomImage(&bytes);
        let mut dst = [0u8; 5];
        rom.read(10, &mut dst);
        assert_eq!(dst, [10, 11, 12, 13, 14]);
        assert_eq!(rom.read_word(4), 0x0405_0607);
    }

    #[test]
    fn an_empty_read_at_the_end_is_allowed() {
        let bytes = image();
        RomImage(&bytes).read(64, &mut []);
    }

    #[test]
    #[should_panic(expected = "outside the ROM image")]
    fn a_read_beyond_the_image_panics() {
        let bytes = image();
        RomImage(&bytes).read(62, &mut [0u8; 4]);
    }

    #[test]
    #[should_panic(expected = "outside the ROM image")]
    fn a_read_one_byte_beyond_the_image_panics() {
        let bytes = image();
        RomImage(&bytes).read(63, &mut [0u8; 2]);
    }

    #[test]
    #[should_panic(expected = "outside the ROM image")]
    fn a_read_that_wraps_the_address_space_panics() {
        let bytes = image();
        RomImage(&bytes).read(u32::MAX, &mut [0u8; 4]);
    }

    #[test]
    fn started_reads_are_counted_and_done_at_once() {
        let bytes = image();
        let rom = RomImage(&bytes);
        let mut reads = AsyncRomReads::new();
        let mut a = [0u8; 2];
        let mut b = [0u8; 3];
        reads.start(&rom, 8, &mut a);
        reads.start(&rom, 20, &mut b);
        assert_eq!((a, b), ([8, 9], [20, 21, 22]));
        assert_eq!(reads.pending(), 2);
        reads.finish_one();
        assert_eq!(reads.pending(), 1);
        reads.start_and_finish(&rom, 0, &mut a);
        assert_eq!(a, [0, 1]);
        assert_eq!(reads.pending(), 1);
        reads.finish_all();
        assert_eq!(reads.pending(), 0);
        // Nothing pending: the loop does not run.
        reads.finish_all();
        assert_eq!(reads.pending(), 0);
    }

    #[test]
    fn a_counter_below_zero_ends_the_loop() {
        // The counter is unsigned and tested as signed.
        let mut reads = AsyncRomReads::with_pending(u32::MAX);
        reads.finish_all();
        assert_eq!(reads.pending(), u32::MAX);
    }

    #[test]
    fn waiting_with_nothing_pending_wraps_the_counter() {
        let mut reads = AsyncRomReads::new();
        reads.finish_one();
        assert_eq!(reads.pending(), u32::MAX);
    }
}
