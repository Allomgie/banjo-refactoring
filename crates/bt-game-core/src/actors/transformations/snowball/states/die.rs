//! The snowball's death (`bs/snowball.c`, state 0x182): the death in place with the snow's
//! burst.
use super::{
    DEATH_SOUND, SnowballBounds, enter_snowball_session, leave_snowball_session, row, scripts,
};
use crate::actors::player::{PlayerSlot, StateHook, StateScript};
use crate::actors::transformations::detonator::states::death_interrupt_hook;
use crate::actors::transformations::snowball::component::spawn_snowball_debris;

/// The camera's height the death in place starts with.
const DEATH_HEIGHT: f32 = 90.0;
/// The room of the burst's emitter (particles).
const BURST_CAPACITY: i32 = 0x32;

/// The death's exit (`func_808003B0_bssnowball`).
#[doc(alias = "func_808003B0_bssnowball")]
pub fn die_exit<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_death_in_place(player);
    leave_snowball_session(world, player);
}

/// The death's enter (`func_808003D8_bssnowball`): the death in place, the sound and the step's
/// sound, two scripts of the burst and the burst's script on a new emitter, then the
/// block's debris.
#[doc(alias = "func_808003D8_bssnowball")]
pub fn die_enter<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let emitter = world.new_emitter(BURST_CAPACITY);
    enter_snowball_session(world, player);
    world.start_death_in_place(player, DEATH_HEIGHT);
    let position = world.player(player).position.get();
    world.play_sound(player, DEATH_SOUND, 1.0, 0x7FFF);
    world.play_step_sound(player, false);
    world.create_from_script(&position, 1.0, 1, scripts::DEATH_FLASH);
    world.create_from_script(&position, 1.0, 1, scripts::DEATH_CLOUDS);
    world.run_particle_script_to(emitter, &position, &position, 1.0, scripts::DEATH_BURST);
    spawn_snowball_debris(world, player);
}

/// The death's update (`func_808004AC_bssnowball`).
#[doc(alias = "func_808004AC_bssnowball")]
pub fn die_update<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    world.update_death_in_place(player);
}

/// The death's row of the state table (`bssnowball_entrypoint_3`).
#[doc(alias = "bssnowball_entrypoint_3")]
pub fn die_hook<W: SnowballBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        die_exit,
        die_enter,
        die_update,
        death_interrupt_hook,
    )
}
