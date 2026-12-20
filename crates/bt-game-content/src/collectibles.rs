//! The collectibles' kinds: the actors that lie in the world and give the player an item.
//!
//! The registry of the placed collectibles is `bt_game_core::collectibles`; the kinds of this module are
//! the content built on it. The family's list of kinds is [`collectible_kinds`].

use bt_game_core::actors::framework::{KindEntry, kind::ActorId};

pub mod bean_seed;
pub mod big_top_ticket;
pub mod cheato_page;
pub mod doubloon;
pub mod empty_honeycomb;
pub mod invisibility_pot;
pub mod pickups;

/// What the collectibles' kinds reach, all kinds together: the union of the kinds' bundles (T27).
/// `bt_game`'s world satisfies it; an adapter implements the traits of one kind's bundle.
pub trait CollectiblesKindsWorld:
    pickups::PickupsServices + empty_honeycomb::EmptyHoneycombServices
{
}

impl<W: pickups::PickupsServices + empty_honeycomb::EmptyHoneycombServices> CollectiblesKindsWorld
    for W
{
}

/// The kinds of the family, each with the actor id it is registered under (the rows of the original's
/// table of getters, `ge/markersDll.c`).
pub fn collectible_kinds<W: CollectiblesKindsWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let mut kinds = pickups::pickup_kinds();
    kinds.push((doubloon::DOUBLOON, doubloon::doubloon_entry()));
    kinds.push((
        big_top_ticket::BIG_TOP_TICKET,
        big_top_ticket::big_top_ticket_entry(),
    ));
    kinds.push((cheato_page::CHEATO_PAGE, cheato_page::cheato_page_entry()));
    kinds.push((
        empty_honeycomb::EMPTY_HONEYCOMB,
        empty_honeycomb::empty_honeycomb_entry(),
    ));
    kinds.push((
        invisibility_pot::INVISIBILITY_POT,
        invisibility_pot::invisibility_pot_entry(),
    ));
    kinds.push((bean_seed::BEAN_SEED, bean_seed::bean_seed_entry()));
    kinds
}
