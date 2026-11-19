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
}
