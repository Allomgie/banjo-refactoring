//! The snowball's roll (`bs/snowball.c`, state 0x17E): the roll angle drives the animation; the
//! snow crunches twice a turn.
use super::{
    CRUNCH_SOUND, JUMP_BUTTON, PREVIOUS_PHASE_SLOT, ROLL_ANIMATION, SnowballBounds,
    apply_stick_speed, crunch_toggle, enter_snowball_session, leave_snowball_session,
    play_loop_smooth, row, set_crunch_toggle, set_turning, snowball_interrupt, sync_roll_animation,
    update_snowball_session,
};
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    TurnMode, YawUpdateMode,
};
use crate::actors::transformations::snowball::component::roll_angle;
use bt_core::math::scalar::remap_clamped;
use bt_render::animation::controller::PlaybackType;

/// The phase of the roll's turn at which the crunch sounds.
const CRUNCH_PHASE: f32 = 0.67;
/// The crunch's volume.
const CRUNCH_VOLUME: i32 = 0x6D60;

/// The roll's exit (`func_80800910_bssnowball`; `bssnowball_entrypoint_0()` gets the player).
#[doc(alias = "func_80800910_bssnowball")]
pub fn roll_exit<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    leave_snowball_session(world, player);
}

/// The roll's enter (`func_80800930_bssnowball`): the fall's animation, modes and turning; the
/// crunch's toggle 0 and the previous phase 1 (the first frame crunches nothing).
#[doc(alias = "func_80800930_bssnowball")]
pub fn roll_enter<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    enter_snowball_session(world, player);
    play_loop_smooth(world, player, ROLL_ANIMATION, 10.0);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED,
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(14),
    );
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_playback_type(PlaybackType::Stopped);
    set_turning(world, player);
    let scratch = &mut world.player_mut(player).scratch;
    set_crunch_toggle(scratch, false);
    scratch.floats[PREVIOUS_PHASE_SLOT] = 1.0;
}

/// Whether the roll's phase crosses the crunch's upwards: it is above the crunch's phase and the
/// previous one was below it.
fn crunch_crossed(previous: f32, phase: f32) -> bool {
    phase > CRUNCH_PHASE && previous < CRUNCH_PHASE
}

/// The crunch's pitch: the horizontal speed from 0..700 to 0.9..1.1, a tenth lower for the
/// toggle set and a tenth higher for it clear.
fn crunch_pitch(speed: f32, toggle: bool) -> f32 {
    let base = remap_clamped(speed, 0.0, 700.0, 0.9, 1.1);
    if toggle { base - 0.1 } else { base + 0.1 }
}

/// The roll's update (`func_808009B0_bssnowball`): the stick's speed, the roll animation and, as
/// the phase crosses 0.67, a crunch; the idle when the stick is dead and the ball stands, the
/// fall when it falls far, the jump on A.
#[doc(alias = "func_808009B0_bssnowball")]
pub fn roll_update<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player);
    apply_stick_speed(world, player, true);
    let phase = sync_roll_animation(world, player);
    let previous = world.player(player).scratch.floats[PREVIOUS_PHASE_SLOT];
    if crunch_crossed(previous, phase) {
        let block = world.player(player);
        let pitch = crunch_pitch(
            block.physics.horizontal_speed(),
            crunch_toggle(&block.scratch),
        );
        world.play_sound_random_pitch(
            player,
            CRUNCH_SOUND,
            pitch - 0.03,
            pitch + 0.03,
            CRUNCH_VOLUME,
        );
        let scratch = &mut world.player_mut(player).scratch;
        let toggle = crunch_toggle(scratch);
        set_crunch_toggle(scratch, !toggle);
    }
    world.player_mut(player).scratch.floats[PREVIOUS_PHASE_SLOT] = phase;
    if world.player(player).stick.zone() == StickZone::Dead && roll_angle(world, player) == 0.0 {
        next = PlayerStateId::SNOWBALL_IDLE;
    }
    if world.player(player).is_falling_far() {
        next = PlayerStateId::SNOWBALL_FALL;
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::SNOWBALL_JUMP;
    }
    update_snowball_session(world, player);
    world.set_state(player, next);
}

/// The roll's row of the state table (`bssnowball_entrypoint_7`).
#[doc(alias = "bssnowball_entrypoint_7")]
pub fn roll_hook<W: SnowballBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        roll_exit,
        roll_enter,
        roll_update,
        snowball_interrupt,
    )
}

#[cfg(test)]
mod tests {
    use super::{crunch_crossed, crunch_pitch};

    #[test]
    fn the_crunch_sounds_when_the_phase_crosses_067_upwards() {
        assert!(crunch_crossed(0.5, 0.7));
        assert!(crunch_crossed(0.0, 0.68));
        assert!(!crunch_crossed(0.7, 0.8), "already above");
        assert!(!crunch_crossed(0.5, 0.6), "not above yet");
        assert!(!crunch_crossed(1.0, 0.2), "the wrap is a fall");
        assert!(
            !crunch_crossed(0.67, 0.8),
            "the previous phase must be below"
        );
        assert!(!crunch_crossed(0.5, 0.67), "the phase must be above");
    }

    #[test]
    fn the_first_frame_after_the_enter_crunches_nothing() {
        // The enter stores 1.0 as the previous phase.
        assert!(!crunch_crossed(1.0, 0.9));
        assert!(!crunch_crossed(1.0, 0.0));
    }

    #[test]
    fn the_crunch_pitch_follows_the_speed_and_the_toggle() {
        assert!((crunch_pitch(0.0, false) - 1.0).abs() < 1e-6);
        assert!((crunch_pitch(0.0, true) - 0.8).abs() < 1e-6);
        assert!((crunch_pitch(700.0, false) - 1.2).abs() < 1e-6);
        assert!((crunch_pitch(700.0, true) - 1.0).abs() < 1e-6);
        assert!((crunch_pitch(350.0, false) - 1.1).abs() < 1e-6);
        // Beyond the range the remap is clamped.
        assert_eq!(crunch_pitch(5000.0, false), crunch_pitch(700.0, false));
        assert_eq!(crunch_pitch(-5.0, true), crunch_pitch(0.0, true));
    }
}
