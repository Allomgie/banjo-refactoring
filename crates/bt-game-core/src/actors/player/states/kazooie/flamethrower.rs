//! `actors::player::states::kazooie::flamethrower` (TU `bs/kaz/flamethrower.c`, overlay
//! `bskazflamethrower`): Kazooie's fire breath (state 0x18B). A copy of the pair's
//! ([`flamethrower`](super::super::flamethrower)) with her animation, marks and offsets, without
//! the pair's expression, squawk and chain timer; the hooks here are thin entries over the pair
//! module's helpers with [`Rider::Kazooie`](super::super::crouch::Rider). The ray source
//! ([`flame_ray_of`](super::super::flamethrower::flame_ray_of)) is the pair module's: both
//! originals are its two arms.

use super::super::crouch::Rider;
use super::super::flamethrower::{
    FlamePhase, FlamethrowerBounds, flame_interrupt, set_flame_phase, update_flame_state,
};
use super::hook_of;
use super::set_scratch_word;
use crate::actors::player::{PlayerSlot, StateHook, StateScript};

/// The exit hook of Kazooie's fire breath: the stop phase.
#[doc(alias = "bskazflamethrower_entrypoint_1")]
#[doc(alias = "_bskazflamethrower_entrypoint_1")]
pub fn kazooie_flamethrower_exit<W: FlamethrowerBounds>(world: &mut W, player: PlayerSlot) {
    set_flame_phase(world, player, Rider::Kazooie, FlamePhase::Stop);
}

/// The enter hook of Kazooie's fire breath: the phase word cleared, then the wind-up.
#[doc(alias = "bskazflamethrower_entrypoint_2")]
#[doc(alias = "_bskazflamethrower_entrypoint_2")]
pub fn kazooie_flamethrower_enter<W: FlamethrowerBounds>(world: &mut W, player: PlayerSlot) {
    set_scratch_word(world, player, 0, 0);
    set_flame_phase(world, player, Rider::Kazooie, FlamePhase::WindUp);
}

/// The update hook of Kazooie's fire breath.
#[doc(alias = "bskazflamethrower_entrypoint_3")]
#[doc(alias = "_bskazflamethrower_entrypoint_3")]
pub fn kazooie_flamethrower_update<W: FlamethrowerBounds>(world: &mut W, player: PlayerSlot) {
    update_flame_state(world, player, Rider::Kazooie);
}

/// Kazooie's fire breath's row of the state table (`D_808003B0_bskazflamethrower`).
#[doc(alias = "bskazflamethrower_entrypoint_4")]
#[doc(alias = "_bskazflamethrower_entrypoint_4")]
#[must_use]
pub fn kazooie_flamethrower_hook<W: FlamethrowerBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_flamethrower_exit::<W>,
        kazooie_flamethrower_enter::<W>,
        kazooie_flamethrower_update::<W>,
        flame_interrupt::<W>,
    )
}
