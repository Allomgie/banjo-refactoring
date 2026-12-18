//! `actors::player::states::kazooie::egg_fire` (TUs `bs/kaz/eggass.c`, `bs/kaz/egghead.c`,
//! overlays `bskazeggass`, `bskazegghead`): Kazooie alone laying an egg from her rear (state
//! 0x68) and shooting one from her beak (state 0x67), out of the crouch. Copies of the pair's two
//! egg states with her animations, marks and offsets: the hooks here are thin entries over the
//! pair module's helpers ([`egg_fire`](super::super::egg_fire), plan §6.1), with her session
//! entered first and left last.

use super::super::egg_fire::{
    EggFire, EggFireBounds, enter_egg_fire, exit_egg_fire, update_egg_fire,
};
use super::hook_of;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{PlayerSlot, StateHook, StateScript};

/// The interrupt entry of Kazooie's egg rows (`func_80099B94`, 4c's).
pub fn kazooie_egg_interrupt<W: EggFireBounds>(world: &mut W, player: PlayerSlot) {
    StateAnswers::answer_interrupt(world, player);
}

/// The enter hook of Kazooie's rear egg.
#[doc(alias = "bskazeggass_entrypoint_0")]
#[doc(alias = "_bskazeggass_entrypoint_0")]
pub fn kazooie_egg_ass_enter<W: EggFireBounds>(world: &mut W, player: PlayerSlot) {
    enter_egg_fire(world, player, EggFire::KAZOOIE_REAR);
}

/// The update hook of Kazooie's rear egg.
#[doc(alias = "bskazeggass_entrypoint_1")]
#[doc(alias = "_bskazeggass_entrypoint_1")]
pub fn kazooie_egg_ass_update<W: EggFireBounds>(world: &mut W, player: PlayerSlot) {
    update_egg_fire(world, player, EggFire::KAZOOIE_REAR);
}

/// The exit hook of Kazooie's rear egg.
#[doc(alias = "bskazeggass_entrypoint_2")]
#[doc(alias = "_bskazeggass_entrypoint_2")]
pub fn kazooie_egg_ass_exit<W: EggFireBounds>(world: &mut W, player: PlayerSlot) {
    exit_egg_fire(world, player, EggFire::KAZOOIE_REAR);
}

/// Kazooie's rear egg's row of the state table (`D_808002C0_bskazeggass`).
#[doc(alias = "bskazeggass_entrypoint_3")]
#[doc(alias = "_bskazeggass_entrypoint_3")]
#[must_use]
pub fn kazooie_egg_ass_hook<W: EggFireBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_egg_ass_exit::<W>,
        kazooie_egg_ass_enter::<W>,
        kazooie_egg_ass_update::<W>,
        kazooie_egg_interrupt::<W>,
    )
}

/// The enter hook of Kazooie's beak egg.
#[doc(alias = "bskazegghead_entrypoint_0")]
#[doc(alias = "_bskazegghead_entrypoint_0")]
pub fn kazooie_egg_head_enter<W: EggFireBounds>(world: &mut W, player: PlayerSlot) {
    enter_egg_fire(world, player, EggFire::KAZOOIE_BEAK);
}

/// The update hook of Kazooie's beak egg.
#[doc(alias = "bskazegghead_entrypoint_1")]
#[doc(alias = "_bskazegghead_entrypoint_1")]
pub fn kazooie_egg_head_update<W: EggFireBounds>(world: &mut W, player: PlayerSlot) {
    update_egg_fire(world, player, EggFire::KAZOOIE_BEAK);
}

/// The exit hook of Kazooie's beak egg.
#[doc(alias = "bskazegghead_entrypoint_2")]
#[doc(alias = "_bskazegghead_entrypoint_2")]
pub fn kazooie_egg_head_exit<W: EggFireBounds>(world: &mut W, player: PlayerSlot) {
    exit_egg_fire(world, player, EggFire::KAZOOIE_BEAK);
}

/// Kazooie's beak egg's row of the state table (`D_808002F0_bskazegghead`).
#[doc(alias = "bskazegghead_entrypoint_3")]
#[doc(alias = "_bskazegghead_entrypoint_3")]
#[must_use]
pub fn kazooie_egg_head_hook<W: EggFireBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_egg_head_exit::<W>,
        kazooie_egg_head_enter::<W>,
        kazooie_egg_head_update::<W>,
        kazooie_egg_interrupt::<W>,
    )
}
