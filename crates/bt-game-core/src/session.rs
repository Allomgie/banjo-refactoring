//! The game session: game mode, multiplayer, the special sequences and the
//! status of the running game (`bt_game::session`).
//!
//! Only the trait the actor framework calls is declared here so far: the
//! owner is stage F's tail (4a interface plan §16, APPLY_DECISIONS #9), and
//! 4b's interface plan (F39) names the methods two groups share. The other
//! methods come with the units that port them.

/// The session as the actor framework and its kit reach it.
pub trait SessionWorld {
    /// Whether a special sequence (an intro, an ending, a demo) runs. The
    /// original's `func_800A9C98` (4b interface plan F39).
    fn in_special_sequence(&mut self) -> bool;

    /// The special sequence's byte as it is (0: none; the auto-spawn asks
    /// for 1). The original's `func_800A9CD0` (`autospawn_snapshot.md`
    /// §5.3).
    fn special_sequence(&mut self) -> u8;

    /// Whether the game runs in the story mode (the game mode of the
    /// original's `func_800D3934`; 4b's `game_mode` is the same state read
    /// as the halfword).
    fn in_story_mode(&mut self) -> bool;

    /// Whether the game runs a replay (the original's `func_800D395C`).
    fn in_replay_mode(&mut self) -> bool;

    /// Whether the replay menu's entry is unlocked (the original's
    /// `_gcfrontend_entrypoint_3`).
    fn replay_entry_unlocked(&mut self, entry: i32) -> bool;
}
