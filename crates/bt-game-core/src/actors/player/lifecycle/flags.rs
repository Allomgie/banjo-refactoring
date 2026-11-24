//! The player flags' block `PlayerFlags` and its functions.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/lifecycle.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::PlayerFlagId;

/// The flags' block (`BaFlag`, +0x80, 0x42 bytes) \[O1: the bytes stay bytes\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerFlags {
    pub bytes: [u8; PlayerFlagId::COUNT],
}
