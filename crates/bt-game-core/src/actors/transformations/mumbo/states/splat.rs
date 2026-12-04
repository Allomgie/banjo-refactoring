//! `actors::transformations::mumbo::states::splat` (TU `bs/mum/splat.c`, overlay `bsmumsplat`):
//! Mumbo's splat (0xFF), the landing flat on the floor after a long fall.

use super::common::{MumboBounds, enter_mumbo_session, leave_mumbo_session, row};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    TurnMode, YawUpdateMode,
};
use crate::actors::transformations::detonator::states::answer_interrupt_later_hook;

/// The splat's animation (index), its duration and its start time.
const SPLAT_ANIMATION: i32 = 0xCB;
const SPLAT_DURATION: f32 = 3.08;
const SPLAT_START: f32 = 0.085;
/// The voice of the fall (volume, volume word).
const SPLAT_VOICE: i32 = 0x50F;
const SPLAT_VOICE_VOLUME: i32 = 0x7FFF;
/// Faster than this the splat puffs dust each frame.
const DUST_ABOVE_SPEED: f32 = 140.0;
/// The animation times of the thud (sound, volume, pitch) and of the end.
const THUD_TIME: f32 = 0.48;
const THUD_SOUND: (i32, f32, i32) = (0x4B1, 0.9, 28000);
const END_TIME: f32 = 0.7414;

/// The splat's enter (`func_80800000_bsmumsplat`): the session, the animation once from its
/// start, the modes, the fall's damage, the voice; standing still without the marker's collision.
#[doc(alias = "func_80800000_bsmumsplat")]
pub fn splat_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_once_from(
        &settings,
        SPLAT_ANIMATION,
        SPLAT_DURATION,
        SPLAT_START,
    );
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(3),
    );
    world.apply_splat_damage(player);
    world.play_voice_with_volume(player, SPLAT_VOICE, 1.0, SPLAT_VOICE_VOLUME);
    let block = world.player_mut(player);
    block.physics.set_velocity(None);
    block.physics.set_target_speed(0.0);
    block.scratch.words[0] = 0;
    world.disable_marker_collision(player);
}

/// The splat's update (`func_808000A0_bsmumsplat`): dust while fast, then a hard fall, the thud,
/// the landing at the end, the water and the death (each later test wins).
#[doc(alias = "func_808000A0_bsmumsplat")]
pub fn splat_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).physics.target_speed() > DUST_ABOVE_SPEED {
        world.puff_cycle(player);
    }
    if world.player(player).is_falling_far() {
        next = PlayerStateId::MUMBO_FALL;
    }
    if world
        .player(player)
        .animation
        .controller()
        .has_passed(THUD_TIME)
    {
        world.play_sound(player, THUD_SOUND.0, THUD_SOUND.1, THUD_SOUND.2);
    }
    if world
        .player(player)
        .animation
        .controller()
        .has_passed(END_TIME)
    {
        next = PlayerStateId::MUMBO_LAND;
    }
    if !world.player(player).is_stable() && world.player(player).in_water() != 0 {
        next = PlayerStateId::MUMBO_SWIM_IDLE;
    }
    if world.health(player) == 0 {
        next = PlayerStateId::MUMBO_DIE;
    }
    world.set_state(player, next);
}

/// The splat's exit (`func_8080019C_bsmumsplat`): the marker collides again, a brief
/// invulnerability, the session's end.
#[doc(alias = "func_8080019C_bsmumsplat")]
pub fn splat_exit<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    world.enable_marker_collision(player);
    world.player_mut(player).make_invulnerable_briefly();
    leave_mumbo_session(world, player);
}

/// The splat's row of the state table (`bsmumsplat_entrypoint_0`).
#[doc(alias = "bsmumsplat_entrypoint_0")]
#[doc(alias = "_bsmumsplat_entrypoint_0")]
pub fn splat_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        splat_exit,
        splat_enter,
        splat_update,
        answer_interrupt_later_hook,
    )
}
