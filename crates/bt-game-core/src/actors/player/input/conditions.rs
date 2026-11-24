//! The conditions that read the input (`PlayerInputWorld` queries; `core2/1E66990.c`).
//!
//! About half of the player's predicates say whether a move may start: an ability learned, and
//! for most of the moves the pair together. This step (4c K0-a) ports [`learned_and_together`]
//! (`func_8008D0A0`, `func_8008D14C`, `func_8008D370` and `func_8008D8E4`, `func_8008D964`),
//! each original with its own ability. The ability alone (`func_8008D544`) and the other
//! conditions belong to later steps.
//!
//! Equivalence decisions:
//!
//! * The plan merges `func_8008D370` into `learned`, the ability alone. The decompilation asks
//!   whether the pair is together there too (`func_800C6E38(8) && func_800A3304(..)`; found by
//!   the oracle): it is one of the moves of [`learned_and_together`].
//! * The original takes the player and passes it through; neither the ability test nor the
//!   party's mode reads it, so the port takes the world only.
//! * The ability is a parameter of the item: each original passes its own literal.
//! * No unit test: a world for it implements `ProgressWorld` and `PartyWorld`, about eighty
//!   methods whose stub macros are private to `actors::framework`; the oracle covers it.

use crate::actors::player::AbilityId;
use crate::actors::player::lifecycle::common::pair_together;
use crate::actors::player::party::PartyWorld;
use crate::subsystems::progress::ProgressWorld;

/// Whether the move of `ability` may start: the ability is learned and the pair is together. The
/// pair is asked only if the ability is learned.
#[doc(alias = "func_8008D0A0")]
#[doc(alias = "func_8008D14C")]
#[doc(alias = "func_8008D370")]
#[doc(alias = "func_8008D8E4")]
#[doc(alias = "func_8008D964")]
pub fn learned_and_together<W: ProgressWorld + PartyWorld>(
    world: &mut W,
    ability: AbilityId,
) -> bool {
    world.ability_learned(ability) && pair_together(world)
}
