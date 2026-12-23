//! Bosses.
//!
//! The TUs this module receives are listed under `bt_game::actors::bosses` in `docs/TU_MAP.md`
//! and `docs/TU_MAP_OVERLAYS.md`. The family's list of kinds is [`boss_kinds`].

use crate::actor_ids::MINGY_JONGO;
use crate::kind::KindEntry;
use bt_game_core::actors::framework::kind::ActorId;
use dragon_brothers::{DragonBrothersServices, dragon_kinds};

pub mod dragon_brothers;
pub mod mingy_jongo;

/// The bundle of the family's kinds, with a blanket impl.
pub trait BossesWorld: DragonBrothersServices + mingy_jongo::MingyWorld {}

impl<W: DragonBrothersServices + mingy_jongo::MingyWorld> BossesWorld for W {}

/// The kinds of the family, each with the actor id it is registered under (the rows of the
/// original's table of getters, `ge/markersDll.c`).
pub fn boss_kinds<W: BossesWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let mut kinds = dragon_kinds::<W>();
    kinds.push((MINGY_JONGO, mingy_jongo::entry::<W>()));
    kinds
}
