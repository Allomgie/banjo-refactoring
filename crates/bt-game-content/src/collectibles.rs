//! The collectibles' kinds: the actors that lie in the world and give the player an item.
//!
//! The registry of the placed collectibles is `bt_game_core::collectibles`; the kinds of this module are
//! the content built on it. The family's list of kinds is [`collectible_kinds`].

use bt_game_core::actors::framework::{KindEntry, kind::ActorId};

pub mod bean_seed;
pub mod big_top_ticket;
pub mod cheato_page;
pub mod doubloon;
pub mod dummy_jiggy;
pub mod empty_honeycomb;
pub mod glowbo;
pub mod honeycomb_energy;
pub mod invisibility_pot;
pub mod jiggy;
pub mod jinjo;
pub mod nests;
pub mod pickups;
pub mod stop_n_swop;

/// What the collectibles' kinds reach, all kinds together: the union of the kinds' bundles (T27).
/// `bt_game`'s world satisfies it; an adapter implements the traits of one kind's bundle.
pub trait CollectiblesKindsWorld:
    pickups::PickupsServices
    + empty_honeycomb::EmptyHoneycombServices
    + jiggy::shared::JiggyServices
    + jinjo::shared::JinjoServices
    + nests::shared::NestsServices
    + honeycomb_energy::shared::HoneyServices
    + glowbo::shared::GlowboServices
    + stop_n_swop::StopNSwopServices
{
}

impl<
    W: pickups::PickupsServices
        + empty_honeycomb::EmptyHoneycombServices
        + jiggy::shared::JiggyServices
        + jinjo::shared::JinjoServices
        + nests::shared::NestsServices
        + honeycomb_energy::shared::HoneyServices
        + glowbo::shared::GlowboServices
        + stop_n_swop::StopNSwopServices,
> CollectiblesKindsWorld for W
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
    kinds.push((jiggy::JIGGY, jiggy::jiggy_entry()));
    kinds.push((
        jiggy::unlock_notice::JIGGY_NOTICE,
        jiggy::unlock_notice::notice_entry(),
    ));
    kinds.push((
        jiggy::collect::JIGGY_COLLECT,
        jiggy::collect::collect_entry(),
    ));
    kinds.push((jiggy::dance::JIGGY_DANCE, jiggy::dance::dance_entry()));
    kinds.push((
        jiggy::bits::JIGGY_BITS_CONTAINER,
        jiggy::bits::container_entry(),
    ));
    kinds.push((jiggy::bits::JIGGY_BITS_PIECE, jiggy::bits::piece_entry()));
    kinds.push((dummy_jiggy::DUMMY_JIGGY, dummy_jiggy::dummy_entry()));
    kinds.push((jinjo::JINJO, jinjo::jinjo_entry()));
    kinds.push((jinjo::VILLAGE_JINJO, jinjo::village_jinjo_entry()));
    kinds.push((
        jinjo::family_cutscene::FAMILY_CUTSCENE,
        jinjo::family_cutscene::family_cutscene_entry(),
    ));
    kinds.extend(nests::nest_kinds());
    kinds.extend(honeycomb_energy::honey_kinds());
    kinds.push((glowbo::GLOWBO, glowbo::glowbo_entry()));
    kinds.push((glowbo::PAID_GLOWBO, glowbo::paid_glowbo_entry()));
    kinds.push((glowbo::PAID_MEGA_GLOWBO, glowbo::paid_mega_glowbo_entry()));
    kinds.push((glowbo::REWARD_GLOWBO, glowbo::reward_glowbo_entry()));
    kinds.extend(stop_n_swop::stop_n_swop_kinds());
    kinds
}
