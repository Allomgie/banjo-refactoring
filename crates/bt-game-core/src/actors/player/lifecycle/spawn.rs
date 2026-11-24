//! A player's birth and placing: the spawn block and its functions.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/spawn.md` fills it in
//! its own step (nothing is ported here yet).

/// The spawn's block (+0x100, 4 bytes): the spawn stores -1 in it; no function reads it
/// (spawn.md §3: kept as a field, the store is O7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpawnState {
    pub word: i32,
}
