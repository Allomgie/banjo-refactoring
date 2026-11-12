//! The pool of positional sound channels (`core2/1EE7080.c`): a few
//! channels per category of sound, each the handle of a source and the frame
//! it was started at. Starting a sound in a category takes the channel that
//! was started longest ago, and stops its sound if it is still playing.
//!
//! # What is ported
//!
//! All six functions of the TU (decomp `dd255b2`; the decomp's dossier lists
//! five, `func_8010DA30` has a K&R definition):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8010D790` | [`ChannelPool::reset`] |
//! | `func_8010D7EC` | [`ChannelPool::free_finished`] |
//! | `func_8010D89C` | [`ChannelPool::free_all`] |
//! | `func_8010D930` | [`ChannelPool::play`] |
//! | `func_8010DA30` | [`ChannelPool::free_channel`] |
//! | `func_8010DA70` | [`ChannelPool::oldest_channel`] |
//!
//! # State: which global became which field
//!
//! | Original | Rust |
//! |---|---|
//! | `D_80136F90` (13 categories of 2 entries of 8 bytes) | [`ChannelPool::channels`] |
//! | `D_80124730` (13 bytes: the channels in use of each category) | [`ChannelPool::channel_counts`] |
//!
//! # Equivalence decisions
//!
//! - **The counts are ROM content.** `D_80124730` is initialised data; the
//!   caller reads it from the ROM and passes it to [`ChannelPool::new`].
//! - **A count above 2 panics.** The original would write into the next
//!   category's entries; the data has counts of 1 and 2 only. The port
//!   stops before it touches the channels of such a category.
//! - **No result.** `func_8010D930` returns 1 in every case;
//!   [`ChannelPool::play`] returns nothing.
//! - **The ignored arguments.** `func_8010DA30` calls `func_800C2FDC` with
//!   three arguments; the callee takes one.
//! - **The distances are code.** The range of a positional channel (200 to
//!   3000) is written as float bits in the original's call without a
//!   prototype; they are the two floats of [`NEAR_DISTANCE`] and
//!   [`FAR_DISTANCE`].

use bt_assets::RomSource;
use bt_core::math::vec3::Vec3;

use super::{Context, Environment, ListenerMode, ReleasePolicy, SoundSources, SourceId};

/// The categories of sound the pool has channels for.
pub const CATEGORY_COUNT: usize = 13;
/// The most channels a category has room for.
pub const CHANNELS_PER_CATEGORY: usize = 2;
/// The distance up to which a positional channel is at full volume.
pub const NEAR_DISTANCE: f32 = 200.0;
/// The distance from which a positional channel is silent.
pub const FAR_DISTANCE: f32 = 3000.0;
/// The start time of a free channel; it sorts before every frame, so a free
/// channel is the oldest.
pub const NOT_STARTED: i32 = -1;
/// The reverb of a channel that is muted above water.
pub const ABOVE_WATER_REVERB: i32 = 0x40;

/// One channel: a source and the frame it was started at (8 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Channel {
    /// The source, or none.
    pub source: SourceId,
    /// The frame counter when the channel was started; [`NOT_STARTED`] for
    /// a channel that is free.
    pub start_time: i32,
}

impl Channel {
    /// A free channel.
    pub const FREE: Channel = Channel {
        source: SourceId::NONE,
        start_time: NOT_STARTED,
    };
}

/// The channels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelPool {
    /// The channels of each category.
    pub channels: [[Channel; CHANNELS_PER_CATEGORY]; CATEGORY_COUNT],
    /// How many channels of each category are in use.
    pub channel_counts: [u8; CATEGORY_COUNT],
}

impl ChannelPool {
    /// A pool as the game has it before [`ChannelPool::reset`]: every channel
    /// zero. `channel_counts` is the original's initialised data
    /// (`D_80124730`).
    pub fn new(channel_counts: [u8; CATEGORY_COUNT]) -> ChannelPool {
        ChannelPool {
            channels: [[Channel::default(); CHANNELS_PER_CATEGORY]; CATEGORY_COUNT],
            channel_counts,
        }
    }

    /// The channels in use, category by category.
    ///
    /// # Panics
    ///
    /// At a category whose count is above [`CHANNELS_PER_CATEGORY`] (module
    /// documentation).
    fn active_mut(&mut self) -> impl Iterator<Item = &mut Channel> {
        self.channels
            .iter_mut()
            .zip(self.channel_counts)
            .flat_map(|(row, count)| &mut row[..usize::from(count)])
    }

    /// Frees every channel without stopping its source.
    #[doc(alias = "func_8010D790")]
    pub fn reset(&mut self) {
        for channel in self.active_mut() {
            *channel = Channel::FREE;
        }
    }

    /// Frees the channels whose source has stopped playing.
    #[doc(alias = "func_8010D7EC")]
    pub fn free_finished(&mut self, sources: &mut SoundSources, env: &mut impl Environment) {
        for channel in self.active_mut() {
            if !channel.source.is_none() && !sources.is_playing(channel.source) {
                Self::free_channel(channel, sources, env);
            }
        }
    }

    /// Frees every channel, finishing the sources it holds.
    #[doc(alias = "func_8010D89C")]
    pub fn free_all(&mut self, sources: &mut SoundSources, env: &mut impl Environment) {
        for channel in self.active_mut() {
            Self::free_channel(channel, sources, env);
        }
    }

    /// Plays a script in the category's channel that was started longest ago.
    /// A channel that is in use gets its source back to its defaults; a free
    /// one gets a new source. A positional sound is audible from 200 to 3000
    /// away. `pan_mode` is negative for a sound that the listener's position
    /// does not change, 0 for one muted under water, and positive for one
    /// muted above it with a reverb of [`ABOVE_WATER_REVERB`].
    #[doc(alias = "func_8010D930")]
    pub fn play<E: Environment, R: RomSource>(
        &mut self,
        sources: &mut SoundSources,
        ctx: &mut Context<'_, E, R>,
        category: usize,
        pan_mode: i32,
        position: Option<&Vec3>,
        script: Option<&[i16]>,
    ) {
        let oldest = self.oldest_index(category);
        if self.channels[category][oldest].source.is_none() {
            self.channels[category][oldest].source = sources.allocate_source(ctx.env);
        } else {
            sources.reinitialize_source(ctx.env, self.channels[category][oldest].source);
        }
        let source = self.channels[category][oldest].source;
        if position.is_some() {
            sources.set_audible_range(source, NEAR_DISTANCE, FAR_DISTANCE);
        }
        sources.set_policy(source, ReleasePolicy::HELD);
        match pan_mode {
            ..=-1 => sources.set_listener_mode(source, ListenerMode::UNAFFECTED),
            0 => sources.set_listener_mode(source, ListenerMode::MUFFLED_UNDERWATER),
            1.. => {
                sources.set_listener_mode(source, ListenerMode::MUFFLED_ABOVE_WATER);
                sources.set_reverb(source, ABOVE_WATER_REVERB);
            }
        }
        sources.run_script(ctx, source, position, script);
        sources.set_release_when_timed_out(source, 0);
        sources.play(ctx, source);
        self.channels[category][oldest].start_time = ctx.frames.frames();
    }

    /// Frees a channel: finishes its source if it holds one, and marks it
    /// free.
    #[doc(alias = "func_8010DA30")]
    pub fn free_channel(
        channel: &mut Channel,
        sources: &mut SoundSources,
        env: &mut impl Environment,
    ) {
        let source = channel.source;
        if !source.is_none() {
            sources.finish(env, source);
            channel.source = SourceId::NONE;
        }
        channel.start_time = NOT_STARTED;
    }

    /// The index of the channel of a category that was started longest ago;
    /// the first of them on a tie.
    fn oldest_index(&self, category: usize) -> usize {
        let mut oldest = 0;
        for channel in 1..usize::from(self.channel_counts[category]) {
            if self.channels[category][channel].start_time
                < self.channels[category][oldest].start_time
            {
                oldest = channel;
            }
        }
        oldest
    }

    /// The channel of a category that was started longest ago.
    #[doc(alias = "func_8010DA70")]
    pub fn oldest_channel(&self, category: usize) -> &Channel {
        &self.channels[category][self.oldest_index(category)]
    }
}
