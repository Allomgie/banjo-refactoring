//! Hag 1, the final boss: Gruntilda in her digging machine at the top of Cauldron Keep (the TUs of
//! `overlays/ch/digger`).
//!
//! [`minions`] are the small helpers she sends out, [`shell`] is the shot of the machine's mortars.
//! [`exit_lift`] takes the player out of the arena after the fight. [`interior`] is the room inside the
//! machine, and [`battery`] is a target in it. [`follower`] is an unseen actor above the machine.
//! Gruntilda, the machine and the other kinds of the arena follow in modules of their own beside
//! them.

pub mod battery;
pub mod exit_lift;
pub mod follower;
pub mod interior;
pub mod minions;
pub mod shell;

/// The messages the kinds of the fight send each other.
pub mod messages {
    use bt_game_core::actors::framework::Message;

    /// Gruntilda has been beaten: the lift out of the arena comes up.
    pub const RAISE_LIFT: Message = Message(0x07);
}
