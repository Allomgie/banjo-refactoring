//! Conga the ape in Witchyworld (TU `ch/conga.c`).
//!
//! Only the message he sends is here so far: Mr. Patch waits for it.

/// The messages Conga sends.
pub mod messages {
    use bt_game_core::actors::framework::messages::Message;

    /// To Mr. Patch: the player may come in.
    pub const WALK_IN: Message = Message(0x0A);
}
