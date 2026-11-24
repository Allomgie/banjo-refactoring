//! The intents (`ActionInput`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/input.md` fills it in
//! its own step (nothing is ported here yet).

/// The intents' block (`BaInput`, +0xA4, 0xC bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ActionInput {
    /// +0x00: the intents that are switched on, one bit per `PlayerIntentId` \[O3\].
    pub enabled: u32,
    /// +0x04: the latches of the two held intents (camera left and right) \[O3\].
    pub armed: u32,
    /// +0x08: the time until the next dive.
    pub dive_cooldown: f32,
}
