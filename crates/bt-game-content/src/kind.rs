//! What a kind module needs of the framework (wave 5's kind pattern, K1 to
//! K7): the descriptor types, the kind's state blocks and the accessors that
//! reach them, and the two helpers for integers kept in float fields.
//!
//! The items live in `bt_game_core::actors::framework`, where the core's own
//! kinds use them too; a kind module imports them from here (P1-17).

pub use bt_game_core::actors::framework::deferred::{float_of_word, word_of};
pub use bt_game_core::actors::framework::{
    ActorInfo, Embeds, KindBlock, KindData, KindDataRef, KindEntry, KindRef, KindState, OverlayRef,
    RawLocal, TimedFade, block, block_mut, block_part, block_part_mut, local, local_mut,
    local_part_mut, set_block,
};
