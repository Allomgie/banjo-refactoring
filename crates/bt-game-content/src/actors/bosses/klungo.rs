//! Klungo, the boss of the three fights in his skull's arenas, and what belongs to him.
//!
//! So far the parts are ported: the [doors] of the arenas, the [forcefield] he
//! drinks himself, his [leaving](leave) after the last fight and the [phial] he throws.

pub mod doors;
pub mod forcefield;
pub mod leave;
pub mod phial;
pub mod shared;
#[cfg(test)]
mod test_world;

/// Klungo's messages: module constants, since the ids have other meanings in other kinds.
pub mod messages {
    use bt_game_core::actors::framework::messages::Message;

    /// The phase of a potion is over: the forcefield goes away. The id is also the catalogue's
    /// [`Message::OWNER_GONE`], which means something else.
    pub const PHASE_OVER: Message = Message(0x2C);
}

/// The ROM content of Klungo's parts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KlungoPartsData {
    /// The arena doors'.
    pub doors: doors::KlungoDoorsData,
    /// The forcefield's.
    pub forcefield: forcefield::ForcefieldData,
    /// The leaving Klungo's.
    pub leave: leave::LeaveData,
    /// The phial's.
    pub phial: phial::PhialData,
}
