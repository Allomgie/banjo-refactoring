//! The drowning (`bsbswim_entrypoint_8`): the death under water with its camera.

use super::*;
use crate::actors::player::{StateTraits, StepTimerId};
use bt_core::math::vec3::rotate_x_then_y;

const DROWN_ANIMATION: i32 = 0xB9;
/// The timer that ends the state (counts down).
const END_TIMER: StepTimerId = StepTimerId(0);
/// The timer the death's points are read from (counts up).
const CLOCK_TIMER: StepTimerId = StepTimerId(1);
const BUBBLE_SOUND: i32 = 0x468;
const GURGLE_SOUND: i32 = 0x467;
const DROWN_VOLUME: i32 = 0x5DC0;
/// The camera the drowning forces.
const DROWN_CAMERA: u8 = 10;

/// The drown's enter hook (`func_808010B8_bsbswim`): whether the end is quick (the previous state
/// hidden from actors or the party's byte), the announcement, the animation, the modes, the
/// session, the approach rate, no velocity, the pitch to 275, the marker's collision off, both
/// timers 0, the breath's mode 3, the gurgle, no first person.
#[doc(alias = "func_808010B8_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    let hidden = world
        .player(player)
        .state
        .previous_has(table, StateTraits::HIDDEN_FROM_ACTORS);
    let quick = hidden || world.party_byte_death();
    scratch::set_quick_death(&mut world.player_mut(player).scratch, u32::from(quick));
    world.announce_death(player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, DROWN_ANIMATION, 0.7);
    set_swim_modes(world, player);
    enter_dive_session(world, player);
    let this = world.player_mut(player);
    this.physics.set_approach_rate(1.0);
    this.physics.set_target_velocity(None);
    this.physics.set_velocity(None);
    this.pitch.set_ideal(275.0);
    this.roll.set_ideal(0.0);
    world.disable_marker_collision(player);
    let this = world.player_mut(player);
    this.step_timers.set(END_TIMER, 0.0);
    this.step_timers.set(CLOCK_TIMER, 0.0);
    world.set_breath_mode(player, 3);
    world.play_voice_with_volume(player, GURGLE_SOUND, 1.0, DROWN_VOLUME);
    world.swim_first_person(player, false);
}

/// The drown's update hook (`func_808011C0_bsbswim`): the sinking velocity, the bubbles' sounds at
/// their points, the bubbles every other frame, the fall's end speed, the death's camera and music
/// at the end of the clock, the death when the timer is out.
#[doc(alias = "func_808011C0_bsbswim")]
pub fn update<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let mut sinking = Vec3::default();
    rotate_x_then_y(&mut sinking, -90.0, 0.0, 0.0, 0.0, 100.0);
    let this = world.player_mut(player);
    this.physics.set_target_velocity(Some(&sinking));
    this.physics.set_velocity(Some(&sinking));
    let delta = world.frame_delta();
    let this = world.player_mut(player);
    this.step_timers.count_up(CLOCK_TIMER, delta);
    let bubble = this.step_timers.rose_through(CLOCK_TIMER, 0.2)
        || this.step_timers.rose_through(CLOCK_TIMER, 0.8)
        || this.step_timers.rose_through(CLOCK_TIMER, 1.4);
    if bubble {
        world.play_voice_with_volume(player, BUBBLE_SOUND, 1.0, DROWN_VOLUME);
    }
    if world.frame_masked(1) == 0 {
        spawn_bubbles_above(world, player, 25.0, &BubbleBox::RISING);
    }
    let this = world.player_mut(player);
    if this.step_timers.is_above(CLOCK_TIMER, 1.55) {
        this.physics.set_vertical_velocity(-50.0);
    }
    if this.step_timers.rose_through(CLOCK_TIMER, 1.9) {
        world.force_camera(player, DROWN_CAMERA);
        let camera = world.dynamic_camera_of(player);
        world.set_death_camera_height(camera, 80.0);
        if scratch::quick_death(&world.player(player).scratch) != 0 {
            world.player_mut(player).step_timers.set(END_TIMER, 0.5);
        } else {
            world.play_death_music(player);
            world.player_mut(player).step_timers.set(END_TIMER, 3.5);
        }
    }
    if world
        .player_mut(player)
        .step_timers
        .count_down(END_TIMER, delta)
    {
        world.trigger_death(player);
    }
    world.set_state(player, PlayerStateId::NONE);
}

/// The drown's exit hook (`func_808013C4_bsbswim`): the first person's mode back, the breath's
/// mode 1, the forced camera cleared, the marker's collision back, the session's end.
#[doc(alias = "func_808013C4_bsbswim")]
pub fn exit<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    world.swim_first_person(player, true);
    world.set_breath_mode(player, 1);
    world.clear_forced_camera(player);
    world.enable_marker_collision(player);
    leave_dive_session(world, player);
}

/// The drown's table (`D_80801EE0_bsbswim`, `bsbswim_entrypoint_8`).
#[doc(alias = "bsbswim_entrypoint_8")]
#[must_use]
pub fn hook<W: DiveBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        exit::<W>,
        enter::<W>,
        update::<W>,
        answer_interrupt_later_hook::<W>,
    )
}
