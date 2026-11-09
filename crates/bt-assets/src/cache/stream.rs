//! Level 3 of the asset cache: the streaming loader (`core2/1EBE020.c`).
//!
//! It inflates an asset over several frames. Four slots; each holds the state
//! of one stream. The decoder is [`bt_rom::compression::Stream`]; this module
//! is the state machine that drives it, one step per call.

use bt_rom::compression::{Block, InflateError, STREAM_CODE_BUDGET, Stream};
use bt_rom::read::RomSource;
use bt_rom::tables::rom_offset;

use super::AssetData;

/// Streams that can run at the same time (`D_8012D560` and its three
/// neighbours, declared separately in the C).
pub const STREAM_SLOTS: usize = 4;

/// Where a stream stands (the `state` byte of the original's slot).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamState {
    /// The stream is done (0).
    Done,
    /// Nothing is read yet (1): the next step allocates the buffers and reads
    /// the first chunk.
    Start,
    /// Between blocks (2): the next step reads a block header.
    BlockHeader,
    /// Inside a dynamic block (3): the next step decodes a budget of codes.
    Decoding,
    /// A block is finished (4): the next step goes on with the next block, or
    /// finishes.
    BlockDone,
}

impl StreamState {
    /// The state a state byte stands for, if it is one of the five.
    pub fn from_code(code: u8) -> Option<StreamState> {
        Some(match code {
            0 => StreamState::Done,
            1 => StreamState::Start,
            2 => StreamState::BlockHeader,
            3 => StreamState::Decoding,
            4 => StreamState::BlockDone,
            _ => return None,
        })
    }

    /// The value of the state byte.
    pub fn code(self) -> u8 {
        match self {
            StreamState::Done => 0,
            StreamState::Start => 1,
            StreamState::BlockHeader => 2,
            StreamState::Decoding => 3,
            StreamState::BlockDone => 4,
        }
    }
}

/// One stream slot.
pub struct StreamSlot {
    /// Where the stream stands.
    pub state: StreamState,
    /// The asset being streamed (`id`, a halfword; -1 marks a slot that is
    /// free to claim).
    pub id: i16,
    /// The number of codes a step of a dynamic block decodes (`limit`).
    pub limit: i16,
    /// The decoder, once the first step has started it.
    pub decoder: Option<Stream>,
}

/// The four stream slots.
#[doc(alias = "D_8012D560")]
#[derive(Default)]
pub struct StreamLoader {
    /// The slots; `None` is a NULL slot pointer.
    pub slots: [Option<StreamSlot>; STREAM_SLOTS],
}

impl StreamLoader {
    /// No stream, as the bss starts.
    pub fn new() -> StreamLoader {
        StreamLoader::default()
    }

    /// The slot that streams asset `id` (`func_800E4730`).
    #[doc(alias = "func_800E4730")]
    pub fn find_slot(&self, id: i32) -> Option<usize> {
        self.slots
            .iter()
            .position(|slot| slot.as_ref().is_some_and(|s| i32::from(s.id) == id))
    }

    /// The first slot that is NULL or marked free (`func_800E47CC`).
    #[doc(alias = "func_800E47CC")]
    pub fn free_slot(&self) -> Option<usize> {
        self.slots
            .iter()
            .position(|slot| slot.as_ref().is_none_or(|s| s.id == -1))
    }

    /// Whether asset `id` is being streamed (`func_800E4AF0`).
    #[doc(alias = "func_800E4AF0")]
    pub fn is_streaming(&self, id: i32) -> bool {
        self.find_slot(id).is_some()
    }

    /// Advances the stream of asset `id` by one step and returns whether it
    /// is done (`func_800E488C`). A stream is started in a free slot if the
    /// asset has none; with no free slot nothing happens and the answer is
    /// `false`.
    ///
    /// # Panics
    ///
    /// If the decoder meets a stream it cannot follow ("undefined in the
    /// port": the original has no checks and reads whatever lies there).
    #[doc(alias = "func_800E488C")]
    pub fn step(&mut self, rom: &impl RomSource, id: i32) -> bool {
        let index = match self.find_slot(id) {
            Some(index) => index,
            None => {
                let Some(index) = self.free_slot() else {
                    return false;
                };
                self.slots[index] = Some(StreamSlot {
                    state: StreamState::Start,
                    id: id as i16,
                    limit: STREAM_CODE_BUDGET,
                    decoder: None,
                });
                index
            }
        };
        let slot = self.slots[index].as_mut().expect("the slot was just found");
        match slot.state {
            StreamState::Done => true,
            StreamState::Start => {
                // The first chunk and the header: the buffers of the original
                // (the table pool, the chunk, the output) belong to the decoder.
                let offset = rom_offset(rom, i32::from(slot.id));
                slot.decoder = Some(Stream::start(rom, offset));
                slot.state = StreamState::BlockHeader;
                false
            }
            StreamState::BlockHeader => {
                let decoder = slot.decoder.as_mut().expect("a started stream");
                match decoder.block_header(rom) {
                    Ok(Block::Dynamic) => {
                        undefined_unless(decoder.prepare_dynamic(rom));
                        slot.state = StreamState::Decoding;
                    }
                    Ok(Block::Stored) => {
                        undefined_unless(decoder.stored_block(rom));
                        slot.state = StreamState::BlockDone;
                    }
                    Ok(Block::Fixed) => {
                        undefined_unless(decoder.fixed_block(rom));
                        slot.state = StreamState::BlockDone;
                    }
                    // Block type 3: the original's switch has no case for it
                    // and the next step reads the next header.
                    Err(InflateError::BadBlockType) => {}
                    Err(error) => undefined_unless(Err(error)),
                }
                false
            }
            StreamState::Decoding => {
                let decoder = slot.decoder.as_mut().expect("a started stream");
                let goes_on = undefined_unless(decoder.decode_step(rom, slot.limit));
                if !goes_on {
                    slot.state = StreamState::BlockDone;
                }
                false
            }
            StreamState::BlockDone => {
                let decoder = slot.decoder.as_ref().expect("a started stream");
                if decoder.is_last() {
                    slot.state = StreamState::Done;
                    true
                } else {
                    slot.state = StreamState::BlockHeader;
                    false
                }
            }
        }
    }

    /// Frees a stream slot and its buffers (`func_800E4B1C`).
    #[doc(alias = "func_800E4B1C")]
    pub fn free_slot_at(&mut self, index: usize) {
        self.slots[index] = None;
    }

    /// Cancels the stream of asset `id`, if there is one (`func_800E4BB8`).
    #[doc(alias = "func_800E4BB8")]
    pub fn cancel(&mut self, id: i32) -> bool {
        match self.find_slot(id) {
            Some(index) => {
                self.free_slot_at(index);
                true
            }
            None => false,
        }
    }

    /// Runs the stream of asset `id` to the end, frees its slot and gives the
    /// asset (`func_800E4BF4`). `None` if the asset is not being streamed.
    ///
    /// The buffer is the size the header says; the bytes the stream did not
    /// write are zero (the original leaves whatever the heap held).
    #[doc(alias = "func_800E4BF4")]
    pub fn finish(&mut self, rom: &impl RomSource, id: i32) -> Option<AssetData> {
        let index = self.find_slot(id)?;
        while !self.step(rom, id) {}
        let slot = self.slots[index].take().expect("the slot is still there");
        let decoder = slot.decoder.expect("a stream that is done was started");
        let size = decoder.inflated_size();
        let mut bytes = decoder.into_output();
        bytes.resize(size, 0);
        Some(AssetData::from_vec(bytes))
    }

    /// Frees every stream slot (`func_800E4CE8`).
    #[doc(alias = "func_800E4CE8")]
    pub fn free_all(&mut self) {
        for index in 0..STREAM_SLOTS {
            self.free_slot_at(index);
        }
    }
}

/// A decoder error is a stream the original does not check: undefined in the
/// port (see `bt_rom::compression`).
fn undefined_unless<T>(result: Result<T, InflateError>) -> T {
    result.unwrap_or_else(|error| panic!("undefined in the port: the stream fails with {error:?}"))
}
