//! The map's population: the hooks of a map's start, frame end and end
//! (`core2/1E7F4D0.c`, `ch/bad/dieDll.c`): wave 4a, group 2
//! (`spawn_respawn.md`, §6.1). **Step K0-D declares [`Population`]**, a
//! field of `Framework`; **step K0-g2 ports** `func_800A5CFC`
//! ([`manager::update`](super::manager::update)); the other lifecycle functions are the unit's rest.
//! The queue of deferred calls is [`deferred`](super::deferred).
//!
//! - **\[E\]** `func_800A5CFC` only calls the manager's update
//!   (`func_800FF62C`). The plan merges it (F54): the alias sits on
//!   [`manager::update`](super::manager::update).

/// The flags of `core2/1E7F4D0.c` that are not the queue's
/// (`Framework::population`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Population {
    /// Whether the actors spawn after the map is loaded (`D_80127115`),
    /// stored as it comes (O1); starts 0, the set-up sets 1.
    pub spawn_after_load: u8,
}
