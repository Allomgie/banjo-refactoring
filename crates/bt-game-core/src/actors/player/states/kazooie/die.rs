//! `actors::player::states::kazooie::die` (TU `bs/kaz/die.c`): the death of Kazooie alone (state
//! 0x101): the knock away from the hit, the bounce with its ring of dust, the death camera, and
//! the shared "player died" sequence after 3.5 seconds. Also the narrow trait
//! [`KazooieMovesServices`] that the eight modules of the group's second unit (`die`,
//! `leg_spring`, `hatch`, `shock_jump`, `ow`, `springy_step_shoes`, `claw_clamber_boots`,
//! `wing_whack`) share: one method per original callee, which the oracle stubs at its address.
//!
//! Equivalence decisions:
//! - The death's phase is word 0 of the state's scratch ([`KazooieDiePhase`], stored raw; the update's
//!   `switch` has no arm for a word it does not know, as in the original) and its speed is float 0.
//! - The yaw away from the hit is the yaw from the hit's origin to the player; the original leaves
//!   the yaw at 0.0 when the two points share their x and z (`yaw_towards_point` returns `None`).
//! - The hit origin is declared `s32[3]` in the C and read as floats by `yaw_towards_point`: the
//!   vector's floats.
//! - The state table (`D_80800460_bskazdie`) is the getter [`kazooie_die_hook`].

use super::{KazooieBounds, hook_of, leave_kazooie_state, scratch_word, set_scratch_word};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::movement::physics::set_physics_mode;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    StateTraits, StepTimerId, TurnMode, YawUpdateMode,
};
use crate::subsystems::camera::CameraRef;
use bt_audio::sfx::{ListenerMode, ReleasePolicy, SourceId};
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::scalar::max_f32;
use bt_core::math::vec3::Vec3;
use bt_render::animation::controller::PlaybackType;
use bt_render::particles::manager::EmitterId;

/// The calls Kazooie's moves make into other units, one method per original callee (the oracle
/// stubs each at its address; plan `kazooie_moves` §9). A new narrow trait (note 12): the concrete
/// world forwards each method to its owner's function. The player's own blocks, the roster and the
/// state's scratch are used directly.
pub trait KazooieMovesServices {
    /// `_badust_entrypoint_5`. A puff of dust along a yaw at a speed, 2 above the position.
    fn puff_low(&mut self, player: PlayerSlot, yaw: f32, speed: f32);
    /// `_badust_entrypoint_9`. A puff behind the feet at the next of three places.
    fn puff_cycle(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_0`. Sets the death trigger.
    fn trigger_death(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_1`. The announcement of a death.
    fn announce_death(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_11`. The interrupt hook of a death state.
    fn answer_death_interrupt(&mut self, player: PlayerSlot);
    /// `func_80099AA8`. The default answer of an interrupt that defers it.
    fn answer_interrupt_later(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_12`. In water the death's own terminal velocity, else the default.
    fn set_death_terminal_velocity(&mut self, player: PlayerSlot);
    /// `func_8009D820`. One of two cries on the voice by a draw.
    fn play_random_cry(&mut self, player: PlayerSlot, pitch: f32);
    /// `func_8009E058`. The death cry, low.
    fn play_death_cry_low(&mut self, player: PlayerSlot);
    /// `func_8009D9D4`. The next sound of the first step list.
    fn play_step_sound(&mut self, player: PlayerSlot);
    /// `_bamotor_entrypoint_1`, `_bamotor_entrypoint_0`, ...: the player's pad rumbles.
    fn rumble(&mut self, player: PlayerSlot, request: RumbleRequest);
    /// `func_800A4DFC`. The camera takes the state's mode.
    fn set_state_camera(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800A4E30`. The forced camera is cleared.
    fn clear_forced_camera(&mut self, player: PlayerSlot);
    /// `func_800A4CA8`. The player's dynamic camera.
    fn dynamic_camera_of(&mut self, player: PlayerSlot) -> Option<CameraRef>;
    /// `_ncbadie_entrypoint_3`. Stores the height the death camera derives its pitch from.
    fn set_death_camera_height(&mut self, camera: Option<CameraRef>, height: f32);
    /// `func_800A0180`. The death's music.
    fn play_death_music(&mut self, player: PlayerSlot);
    /// `func_8009514C`. Closes both eyes.
    fn close_eyes(&mut self, player: PlayerSlot);
    /// `func_8009D3A8`. The pitch and roll aligned to the floor at the full scale.
    fn align_to_floor(&mut self, player: PlayerSlot, reversed: bool);
    /// `baphysics_reset_terminal_velocity`. The terminal velocity back to the default.
    fn reset_terminal_velocity(&mut self, player: PlayerSlot);
    /// `func_8009DF94`. A sound on the effect source at a volume.
    fn play_effect_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009DEC0`. A sound on the voice source at a pitch and a volume drawn between two each.
    fn play_voice_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch: (f32, f32),
        volume: (i32, i32),
    );
    /// `func_8010114C`. Sends a message to the actor of a marker; the answer.
    fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32;
    /// `func_800FC660`. Starts a music track.
    fn start_track(&mut self, track: i32);
    /// `_badata_entrypoint_32`. The state a player under a control lock goes on in.
    fn locked_player_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `func_8009DBF0`. A sound at the plain volume.
    fn play_sound_plain(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_8009DF58`. A sound on the effect source.
    fn play_effect(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_80092C24`. The point of the model the sparks come from.
    fn model_point(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800BBCB8` with the spark script of the shock spring pad (a ROM table of the
    /// overlay: the concrete world names it): a spark particle at a point.
    fn spawn_shock_sparks(&mut self, point: &Vec3);
    /// `func_8001211C`. The frames counted so far.
    fn frame_number(&mut self) -> i32;
    /// `func_800C2E04`. Takes a sound source of the pool.
    fn allocate_source(&mut self) -> SourceId;
    /// `func_800C3418`. How the listener's place changes the source's volume.
    fn set_listener_mode(&mut self, source: SourceId, mode: ListenerMode);
    /// `func_800C2E40`. Puts the source back to its initial state.
    fn reinitialize_source(&mut self, source: SourceId);
    /// `func_800C330C`. When the pool frees the source.
    fn set_release_policy(&mut self, source: SourceId, policy: ReleasePolicy);
    /// `func_800C301C`. The sound a source plays.
    fn set_source_sound(&mut self, source: SourceId, sound: i32);
    /// `func_800C3730`. The pitch's sweep of a source.
    fn set_pitch_sweep(&mut self, source: SourceId, pitch: f32, limit: f32, speed: f32);
    /// `func_800C3BDC`. Plays a source.
    fn play_source(&mut self, source: SourceId);
    /// `func_800C2FDC`. Gives a source back.
    fn finish_source(&mut self, source: SourceId);
    /// `babounce_entrypoint_4`. Starts a knockback of a mode.
    fn start_knockback(&mut self, player: PlayerSlot, mode: i32);
    /// `babounce_entrypoint_3`. Ends the knockback.
    fn end_knockback(&mut self, player: PlayerSlot);
    /// `babounce_entrypoint_6`. Stores the knockback's two durations and plays its animation up to
    /// a point.
    fn play_knockback_animation_with(
        &mut self,
        player: PlayerSlot,
        animation: i32,
        range_end: f32,
        duration: f32,
        landing_duration: f32,
    );
    /// `babounce_entrypoint_2`. Whether the knockback has thrown the player into the air.
    fn knocked_into_air(&mut self, player: PlayerSlot) -> bool;
    /// `babounce_entrypoint_9`. Whether the knockback is done.
    fn knockback_done(&mut self, player: PlayerSlot) -> bool;
    /// `bashoes_entrypoint_16`. The springy step shoes' small puff.
    fn spring_puff_small(&mut self, player: PlayerSlot);
    /// `bashoes_entrypoint_17`. The springy step shoes' large puff.
    fn spring_puff_large(&mut self, player: PlayerSlot);
    /// `bamovespline_entrypoint_1`. Whether the player moves backwards along the path within a
    /// radius of its start.
    fn near_path_start(&mut self, player: PlayerSlot, radius: f32) -> bool;
    /// `bashoessuck_entrypoint_3`. Starts the wall walk.
    fn enter_wall_walk(&mut self, player: PlayerSlot);
    /// `bashoessuck_entrypoint_2`. Leaves the wall walk.
    fn leave_wall_walk(&mut self, player: PlayerSlot);
    /// `bashoessuck_entrypoint_4`. A frame of the wall walk.
    fn update_wall_walk(&mut self, player: PlayerSlot);
    /// `bashoessuck_entrypoint_5`. Tries to attach the boots to a wall path from a point.
    fn attach_to_clamber(&mut self, player: PlayerSlot, from: &Vec3) -> bool;
    /// `bashoessuck_entrypoint_1`. Where the player leaves the wall walk.
    fn clamber_exit_point(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8009CA70`. Whether a state's row has a trait.
    fn state_has(&mut self, player: PlayerSlot, state: PlayerStateId, traits: StateTraits) -> bool;
    /// `func_800A4DA4`. Forces a camera type.
    fn force_camera(&mut self, player: PlayerSlot, mode: u8);
    /// `func_800B5BE4`. The emitter of a slot of the shared emitters (the move group's).
    fn slot_emitter(&mut self, slot: i32) -> EmitterId;
    /// `func_800BA77C`. The rotation the emitter's particles start with.
    fn set_initial_rotation(&mut self, emitter: EmitterId, x: i16, y: i16, z: i16);
    /// `func_800BA670`. The asset the emitter's particles draw.
    fn set_emitter_asset(&mut self, emitter: EmitterId, asset: u16);
    /// `func_800BABB8` with the wing trail's script (a ROM table of the overlay: the concrete
    /// world names it): runs it on the emitter at a point.
    fn run_wing_trail_script(&mut self, emitter: EmitterId, point: &Vec3);
    /// `func_800F3BD0`. The position of a bone of the player's model.
    fn bone_position(&mut self, player: PlayerSlot, bone: i32) -> Vec3;
    /// `func_800F3780` over the ground wing whack's speed curve (a ROM table of the overlay: the
    /// concrete world names it, 44 points): the speed at an animation time.
    fn wing_whack_speed(&mut self, time: f32) -> f32;
}

/// The bound of the eight modules: the family's bound and the moves' services.
pub trait KazooieMovesBounds: KazooieBounds + KazooieMovesServices {}

impl<W> KazooieMovesBounds for W where W: KazooieBounds + KazooieMovesServices {}

/// The death's phase, word 0 of the scratch (T2): 0 the knock away, 2 the bounce after the
/// landing, 3 finished (1 is unused).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KazooieDiePhase {
    /// The knock away: in the air until about to land.
    Thrown = 0,
    /// The bounce after the landing, the dust and the slowing down.
    Bounce = 2,
    /// Finished: waiting for the timer.
    Done = 3,
}

impl KazooieDiePhase {
    /// The phase a word names; `None` for any other word (the original's `switch` has no arm).
    #[must_use]
    pub fn from_word(word: u32) -> Option<KazooieDiePhase> {
        match word {
            0 => Some(KazooieDiePhase::Thrown),
            2 => Some(KazooieDiePhase::Bounce),
            3 => Some(KazooieDiePhase::Done),
            _ => None,
        }
    }

    /// The word of the phase.
    #[must_use]
    pub fn word(self) -> u32 {
        self as u32
    }
}

/// The death's phase (word 0).
const PHASE: usize = 0;
/// The death's speed (float 0, +0x16C).
const SPEED: usize = 0;
/// The timer of the death (0).
const TIMER: StepTimerId = StepTimerId(0);

/// The death's animation (`ASSET_CA_ANIM_BZKAZDIE_UNKNOWN`).
const DIE_ANIMATION: i16 = 0xCA;
/// The speed the knock sends the player away at.
const KNOCK_SPEED: f32 = 250.0;
/// The speed above which the bounce makes dust.
const DUST_SPEED: f32 = 140.0;
/// What the speed falls by in a frame of the bounce.
const SPEED_LOSS: f32 = 12.0;
/// The distance to the floor at which the knock lands.
const LAND_HEIGHT: i32 = 130;

/// A ring of eight puffs of dust, 45 degrees apart (`func_80800000_bskazdie`, F1; C1).
#[doc(alias = "func_80800000_bskazdie")]
pub fn dust_ring<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let mut angle = 0.0_f32;
    while angle < 360.0 {
        world.puff_low(player, angle, 230.0);
        angle += 45.0;
    }
}

/// The death's enter hook (`bskazdie_entrypoint_0`, F2; C2): the animation's first part, the
/// announcement, the cry, the knock away from the hit with the camera and the music.
#[doc(alias = "bskazdie_entrypoint_0")]
pub fn kazooie_die_enter<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    super::enter_kazooie_state(world, player);
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(DIE_ANIMATION);
    controller.set_subrange(0.0, 0.246);
    controller.set_duration(3.7);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    world.announce_death(player);
    world.play_random_cry(player, 1.8);
    let this = world.player(player);
    let position = this.position.get();
    let origin = this.common.hit_origin();
    let away = yaw_towards_point(&origin, &position).unwrap_or(0.0);
    let this = world.player_mut(player);
    this.scratch.floats[SPEED] = KNOCK_SPEED;
    this.yaw.set_ideal(away + 180.0);
    this.yaw.apply_ideal();
    this.physics.set_target_speed(KNOCK_SPEED);
    this.physics.set_target_yaw(away);
    let target = this.physics.target_speed();
    this.physics.set_horizontal_velocity(away, target);
    this.animation.set_update_mode(PlayerAnimUpdateMode::NORMAL);
    this.yaw.set_update_mode(YawUpdateMode(1));
    this.turn_control.set_mode(TurnMode(2));
    set_physics_mode(world, player, PlayerPhysicsMode(3));
    let this = world.player_mut(player);
    this.physics.set_vertical_velocity(510.0);
    this.physics.set_gravity(-1400.0);
    this.pitch.set_rate(1000.0, 12.0);
    world.set_state_camera(player, 10);
    let camera = world.dynamic_camera_of(player);
    world.set_death_camera_height(camera, 30.0);
    world.play_death_music(player);
    world.player_mut(player).step_timers.set(TIMER, 3.5);
    world.disable_marker_collision(player);
    world.close_eyes(player);
    set_scratch_word(world, player, PHASE, KazooieDiePhase::Thrown.word());
}

/// The death's update hook (`bskazdie_entrypoint_1`, F2; C2): the thrown player lands and bounces,
/// the bounce slows down with its dust, and after 3.5 seconds the shared death sequence starts.
#[doc(alias = "bskazdie_entrypoint_1")]
pub fn kazooie_die_update<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    world.set_death_terminal_velocity(player);
    let speed = world.player(player).scratch.floats[SPEED];
    world.player_mut(player).physics.set_target_speed(speed);
    world.align_to_floor(player, false);
    match KazooieDiePhase::from_word(scratch_word(world, player, PHASE)) {
        Some(KazooieDiePhase::Done) | None => {}
        Some(KazooieDiePhase::Thrown) => {
            if world.about_to_land(player, LAND_HEIGHT) {
                let this = world.player_mut(player);
                let controller = this.animation.controller_mut();
                controller.set_subrange(0.0, 1.0);
                controller.set_playback_type(PlaybackType::Once);
                this.physics.set_vertical_velocity(400.0);
                world.play_death_cry_low(player);
                world.play_step_sound(player);
                world.rumble(
                    player,
                    RumbleRequest::Fading {
                        start: 1.0,
                        end: 1.0,
                        duration: 0.4,
                    },
                );
                dust_ring(world, player);
                set_scratch_word(world, player, PHASE, KazooieDiePhase::Bounce.word());
            }
        }
        Some(KazooieDiePhase::Bounce) => {
            let slowed = max_f32(world.player(player).scratch.floats[SPEED] - SPEED_LOSS, 0.0);
            world.player_mut(player).scratch.floats[SPEED] = slowed;
            if slowed > DUST_SPEED {
                world.puff_cycle(player);
            }
            let this = world.player_mut(player);
            if this.animation.is_at(0.6538) {
                this.animation.controller_mut().set_duration(4.0);
            }
            if this.animation.is_stopped() {
                set_scratch_word(world, player, PHASE, KazooieDiePhase::Done.word());
                world.player_mut(player).scratch.floats[SPEED] = 0.0;
            }
        }
    }
    let delta = world.frame_delta();
    if world
        .player_mut(player)
        .step_timers
        .count_down(TIMER, delta)
    {
        world.trigger_death(player);
    }
    world.set_state(player, PlayerStateId::NONE);
}

/// The death's exit hook (`bskazdie_entrypoint_2`, F2; C2): the gravity back, the pitch and roll
/// ideals 0, the forced camera cleared, the eyes open, the common exit.
#[doc(alias = "bskazdie_entrypoint_2")]
pub fn kazooie_die_exit<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    let this = world.player_mut(player);
    this.pitch.set_ideal(0.0);
    this.roll.set_ideal(0.0);
    world.clear_forced_camera(player);
    world.open_eyes(player);
    leave_kazooie_state(world, player);
}

/// The death's state table (`D_80800460_bskazdie`, `bskazdie_entrypoint_3`): the hook of a script.
#[doc(alias = "bskazdie_entrypoint_3")]
#[must_use]
pub fn kazooie_die_hook<W: KazooieMovesBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_die_exit::<W>,
        kazooie_die_enter::<W>,
        kazooie_die_update::<W>,
        W::answer_death_interrupt,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phases_round_trip_and_other_words_name_none() {
        assert_eq!(KazooieDiePhase::from_word(0), Some(KazooieDiePhase::Thrown));
        assert_eq!(KazooieDiePhase::from_word(2), Some(KazooieDiePhase::Bounce));
        assert_eq!(KazooieDiePhase::from_word(3), Some(KazooieDiePhase::Done));
        for phase in [
            KazooieDiePhase::Thrown,
            KazooieDiePhase::Bounce,
            KazooieDiePhase::Done,
        ] {
            assert_eq!(KazooieDiePhase::from_word(phase.word()), Some(phase));
        }
        for word in [1, 4, 5, u32::MAX] {
            assert_eq!(KazooieDiePhase::from_word(word), None);
        }
    }
}
