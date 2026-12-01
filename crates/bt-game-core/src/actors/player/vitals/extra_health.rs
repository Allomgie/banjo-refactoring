//! The extra health (`overlays/gc/extra.c`).
//!
//! The honeycombs a player collects raise the highest health of every transformation but the
//! snowball's. The count is a 3-bit field of the game flags (from flag 0x4EA); at most
//! [`EXTRA_HEALTH_MAX`] are counted, although the field could hold 7.
//!
//! Equivalence decisions:
//!
//! * The original's `gcextra_entrypoint_0` has no `return` in its definition; the assembly hands
//!   the counter's result through, so [`extra_health`] returns it.
//! * [`add_extra_health`] refills the table through [`init_health`], as the original does: the
//!   health the player had is lost.

use crate::actors::player::PlayersState;
use crate::actors::player::vitals::health::init_health;
use crate::subsystems::progress::{GameFlag, ProgressWorld};

/// The first of the three game flags that count the extra health.
const EXTRA_HEALTH_FLAG: GameFlag = GameFlag(0x4EA);

/// How many flags the count takes.
const EXTRA_HEALTH_BITS: i32 = 3;

/// The most extra health the game counts (`gcextra_entrypoint_1`).
#[doc(alias = "gcextra_entrypoint_1")]
pub const EXTRA_HEALTH_MAX: i32 = 5;

/// The extra health collected so far (`gcextra_entrypoint_0`).
#[doc(alias = "gcextra_entrypoint_0")]
pub fn extra_health<W: ProgressWorld>(world: &mut W) -> i32 {
    world.progress_counter(EXTRA_HEALTH_FLAG, EXTRA_HEALTH_BITS)
}

/// Adds extra health, at most up to [`EXTRA_HEALTH_MAX`], then fills the health table again
/// (`gcextra_entrypoint_2`).
#[doc(alias = "gcextra_entrypoint_2")]
pub fn add_extra_health<W: PlayersState + ProgressWorld>(world: &mut W, amount: i32) {
    let total = extra_health(world)
        .wrapping_add(amount)
        .min(EXTRA_HEALTH_MAX);
    world.set_progress_counter(EXTRA_HEALTH_FLAG, total, EXTRA_HEALTH_BITS);
    init_health(world);
}
