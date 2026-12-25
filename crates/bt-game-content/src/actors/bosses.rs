//! Bosses.
//!
//! The TUs this module receives are listed under `bt_game::actors::bosses` in `docs/TU_MAP.md`
//! and `docs/TU_MAP_OVERLAYS.md`. The family's list of kinds is [`boss_kinds`].

use crate::actor_ids::{
    KLUNGO_DOOR_LEFT, KLUNGO_DOOR_RIGHT, KLUNGO_FORCEFIELD, KLUNGO_LEAVE, KLUNGO_PHIAL,
    KLUNGO_PHIAL_TRAIL, MINGY_JONGO, MINGY_JONGO_ARENA_PROP, MINGY_JONGO_FLASH, MINGY_JONGO_SPELL,
};
use crate::actors::enemies::ai::flyer::FlyerWorld;
use crate::kind::KindEntry;
use bt_game_core::actors::framework::kind::ActorId;
use dragon_brothers::dragon_kinds;
use dragon_brothers::shared::{DragonPartsServices, part_kinds};
use hag1::battery::{Hag1BatteryWorld, battery_kinds};
use hag1::exit_lift::{ExitLiftWorld, exit_lift_kinds};
use hag1::follower::follower_kinds;
use hag1::interior::{InteriorWorld, interior_kinds};
use hag1::minions::fly::fly_minion_kinds;
use hag1::minions::ground::{GroundMinionWorld, ground_minion_kinds};
use hag1::minions::spawner::{MinionSpawnerWorld, minion_spawner_kinds};
use hag1::shell::{ShellWorld, shell_kinds};
use klungo::doors::KlungoDoorsServices;
use klungo::shared::KlungoPartsWorld;
use klungo::{doors, forcefield, leave, phial};
use lord_woo_fak_fak::{LordWooFakFakServices, lord_woo_fak_fak_kinds};
use mingy_jongo::shared::MingyPartsWorld;
use mingy_jongo::{arena_prop, flash, spell};
use mr_patch::{MrPatchServices, mr_patch_kinds};
use old_king_coal::{OldKingCoalServices, old_king_coal_kinds};
use terry::aftermath::{AftermathServices, aftermath_kinds};
use terry::arena_bits::{ArenaBitsServices, arena_bits_kinds};
use terry::phlegm::{PhlegmServices, phlegm_kinds};
use terry::phlegm_spitter::spitter_kinds;
use terry::{TerryServices, terry_kinds};

pub mod dragon_brothers;
pub mod hag1;
pub mod klungo;
pub mod lord_woo_fak_fak;
pub mod mingy_jongo;
pub mod mr_patch;
pub mod old_king_coal;
pub mod terry;

/// The bundle of the family's kinds, with a blanket impl.
pub trait BossesWorld:
    AftermathServices
    + ArenaBitsServices
    + DragonPartsServices
    + ExitLiftWorld
    + FlyerWorld
    + GroundMinionWorld
    + Hag1BatteryWorld
    + InteriorWorld
    + KlungoDoorsServices
    + KlungoPartsWorld
    + LordWooFakFakServices
    + MingyPartsWorld
    + MinionSpawnerWorld
    + MrPatchServices
    + OldKingCoalServices
    + PhlegmServices
    + ShellWorld
    + TerryServices
{
}

impl<W> BossesWorld for W where
    W: AftermathServices
        + ArenaBitsServices
        + DragonPartsServices
        + KlungoDoorsServices
        + KlungoPartsWorld
        + LordWooFakFakServices
        + MingyPartsWorld
        + MrPatchServices
        + OldKingCoalServices
        + PhlegmServices
        + ShellWorld
        + TerryServices
        + FlyerWorld
        + GroundMinionWorld
        + MinionSpawnerWorld
        + ExitLiftWorld
        + Hag1BatteryWorld
        + InteriorWorld
{
}

/// The kinds of the family, each with the actor id it is registered under (the rows of the
/// original's table of getters, `ge/markersDll.c`).
pub fn boss_kinds<W: BossesWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let mut kinds = dragon_kinds::<W>();
    kinds.extend(part_kinds::<W>());
    kinds.extend(terry_kinds::<W>());
    kinds.extend(aftermath_kinds::<W>());
    kinds.extend(arena_bits_kinds::<W>());
    kinds.extend(phlegm_kinds::<W>());
    kinds.extend(spitter_kinds::<W>());
    kinds.extend(mr_patch_kinds::<W>());
    kinds.extend(lord_woo_fak_fak_kinds::<W>());
    kinds.extend(shell_kinds::<W>());
    kinds.extend(old_king_coal_kinds::<W>());
    kinds.extend([
        (MINGY_JONGO, mingy_jongo::entry::<W>()),
        (MINGY_JONGO_SPELL, spell::entry::<W>()),
        (MINGY_JONGO_ARENA_PROP, arena_prop::entry::<W>()),
        (MINGY_JONGO_FLASH, flash::entry::<W>()),
    ]);
    kinds.extend([
        (KLUNGO_DOOR_LEFT, doors::left_entry::<W>()),
        (KLUNGO_DOOR_RIGHT, doors::right_entry::<W>()),
        (KLUNGO_FORCEFIELD, forcefield::entry::<W>()),
        (KLUNGO_LEAVE, leave::entry::<W>()),
        (KLUNGO_PHIAL, phial::phial_entry::<W>()),
        (KLUNGO_PHIAL_TRAIL, phial::trail_entry::<W>()),
    ]);
    kinds.extend(fly_minion_kinds::<W>());
    kinds.extend(ground_minion_kinds::<W>());
    kinds.extend(minion_spawner_kinds::<W>());
    kinds.extend(exit_lift_kinds::<W>());
    kinds.extend(interior_kinds::<W>());
    kinds.extend(battery_kinds::<W>());
    kinds.extend(follower_kinds::<W>());
    kinds
}
