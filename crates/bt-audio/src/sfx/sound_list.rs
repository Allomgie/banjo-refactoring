//! The overlay's list of interface sounds (`overlays/gc/audiolist.c`): a
//! table of sound scripts that the pause menu, the dialog, the switches and a
//! few more play by index.
//!
//! # What is ported
//!
//! | Original | Rust |
//! |---|---|
//! | `gcaudiolist_entrypoint_0` | [`SoundList::play`] |
//! | `gcaudiolist_entrypoint_1` | [`SoundList::play_with_volume`] |
//!
//! # Equivalence decisions
//!
//! - **The scripts are ROM content.** The table `D_808000F0_gcaudiolist` and
//!   the scripts it points to are the overlay's initialised data; the caller
//!   reads them from the overlay and passes them to [`SoundList::new`].
//! - **The index is checked.** The original reads the table at any index;
//!   the callers pass 0 to 7. The port panics for an index the table does
//!   not have.
//! - **The volume is the script default.** `gcaudiolist_entrypoint_1` sets
//!   the default volume that the scripts' opcode 30 uses, and plays; it
//!   restores nothing.

use bt_assets::RomSource;

use super::{Context, Environment, SoundSources};

/// The list of interface sounds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundList {
    /// The scripts, by index.
    scripts: Vec<Vec<i16>>,
}

impl SoundList {
    /// A list from the overlay's table.
    pub fn new(scripts: Vec<Vec<i16>>) -> SoundList {
        SoundList { scripts }
    }

    /// The script of sound `index`.
    fn script(&self, index: i32) -> &[i16] {
        usize::try_from(index)
            .ok()
            .and_then(|at| self.scripts.get(at))
            .unwrap_or_else(|| panic!("the sound list has no sound {index}"))
    }

    /// Plays sound `index` of the list.
    #[doc(alias = "gcaudiolist_entrypoint_0")]
    pub fn play<E: Environment, R: RomSource>(
        &self,
        sources: &mut SoundSources,
        ctx: &mut Context<'_, E, R>,
        index: i32,
    ) {
        sources.play_script(ctx, None, Some(self.script(index)));
    }

    /// Sets the default volume of the scripts to `volume`, then plays sound
    /// `index` of the list.
    #[doc(alias = "gcaudiolist_entrypoint_1")]
    pub fn play_with_volume<E: Environment, R: RomSource>(
        &self,
        sources: &mut SoundSources,
        ctx: &mut Context<'_, E, R>,
        index: i32,
        volume: i32,
    ) {
        sources.set_default_volume(volume);
        sources.play_script(ctx, None, Some(self.script(index)));
    }
}
