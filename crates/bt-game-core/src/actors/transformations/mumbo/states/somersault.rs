//! `actors::transformations::mumbo::states::somersault` (TU `bs/mum.c`): Mumbo's somersault
//! (0xEE), the hard fall's spin: the pitch turns on until the ground, then the hard landing.

use super::common::{
    MumboBounds, apply_mumbo_stick_speed, enter_mumbo_session, leave_mumbo_session,
    mumbo_interrupt, row,
};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    TurnMode, YawUpdateMode,
};

/// The somersault's animation and its duration.
const SPIN_ANIMATION: (i32, f32) = (0xBC, 0.35);
/// The model's height offset while the somersault runs.
const SPIN_HEIGHT: f32 = 60.0;
/// The voice's sound, pitch and volume.
const SPIN_VOICE: (i32, f32, i32) = (0x5A3, 1.0, 0x7FFF);
/// How far above the ground the spin stops at the upright pitch, and that pitch.
const UPRIGHT_HEIGHT: i32 = 0x190;
const UPRIGHT_PITCH: f32 = 180.0;
/// What the pitch turns by each frame.
const PITCH_STEP: f32 = 20.0;

/// The somersault's exit (`func_80800FA4_bsmum`): the session's end, the pitch and the roll
/// levelled, the model's offset 0 and the voice stopped.
#[doc(alias = "func_80800FA4_bsmum")]
pub fn somersault_exit<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    leave_mumbo_session(world, player);
    let block = world.player_mut(player);
    block.level_out();
    block.model.set_offset_height(0.0);
    world.stop_voice(player);
}

/// The somersault's enter (`func_80800FE0_bsmum`): the session, the animation as a loop, the
/// modes, the offset and the voice.
#[doc(alias = "func_80800FE0_bsmum")]
pub fn somersault_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop(&settings, SPIN_ANIMATION.0, SPIN_ANIMATION.1);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    world
        .player_mut(player)
        .model
        .set_offset_height(SPIN_HEIGHT);
    world.play_voice_with_volume(player, SPIN_VOICE.0, SPIN_VOICE.1, SPIN_VOICE.2);
}

/// The somersault's update (`func_80801058_bsmum`): the stick's speed; the pitch turns by 20 a
/// frame, or is upright near the ground; the water is the swim's entry, the floor the hard
/// landing.
#[doc(alias = "func_80801058_bsmum")]
pub fn somersault_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    apply_mumbo_stick_speed(world, player);
    if world.about_to_land(player, UPRIGHT_HEIGHT) {
        world.player_mut(player).pitch.set_ideal(UPRIGHT_PITCH);
    } else {
        let pitch = &mut world.player_mut(player).pitch;
        pitch.set_ideal(pitch.ideal() + PITCH_STEP);
    }
    if world.player(player).in_water() != 0 {
        next = PlayerStateId::MUMBO_SWIM_ENTRY;
    }
    if world.player(player).is_stable() {
        next = PlayerStateId::MUMBO_SPLAT;
    }
    world.set_state(player, next);
}

/// The somersault's row of the state table (`bsmum_entrypoint_14`).
#[doc(alias = "bsmum_entrypoint_14")]
#[doc(alias = "_bsmum_entrypoint_14")]
pub fn somersault_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        somersault_exit,
        somersault_enter,
        somersault_update,
        mumbo_interrupt,
    )
}
