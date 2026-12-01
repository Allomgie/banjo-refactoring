//! The helpers of the states (`StateHelpers`): decisions, modes, turning, music.
//!
//! Step 4c K0-a ported [`fall_time`] (`func_8009F3BC`), the knockback's flight time; step K1b added
//! [`fall_state`] (`func_8009F354`). The rest of the group (wave 4c's rest of `g3/helpers`, worker
//! w3) adds the rest of `core2/1E78BF0.c`'s helpers: the view helpers ([`yaw_to_view`],
//! [`offset_from_view`]), the decisions ([`jump_state`], [`state_from_buttons`],
//! [`state_from_flags`], [`attack_state`]), the modes and the animation ([`update_speed_animation`],
//! [`Player::start_walk_animation`], [`set_modes`], [`apply_look_animation`]), the turning
//! ([`Player::face_control_lock_target`], [`Player::face_point`], [`Player::turn_to_point`],
//! [`Player::level_out`]) and the music ([`play_death_music`], [`cancel_held_jiggy_dance`]).
//!
//! `func_8009F300` (the block's size) is dropped (D-20). `func_8009FE58` is a wrapper of the
//! footsteps' refresh and is merged with its callee ([`crate::actors::player::effects::footsteps::refresh_footsteps`]).
//!
//! The calls into other modules are the narrow trait [`HelperServices`] (the input, the party, the
//! camera, the music, the states' and the drone's entries): a function takes the world it needs, and
//! the real world's implementation forwards each method to the module's own trait.
//!
//! Equivalence decisions:
//!
//! * [`fall_state`] sets the flag before it asks the look-up, and answers `NONE` when the
//!   falling state is the one the player is in (the answers' callers keep the state then).
//! * [`fall_time`] steps with the original's sixtieth of a second and the three updates in its
//!   order (R-4.5a): no closed formula, so every rounding of the `f32` steps is the original's.
//! * It does not end for an acceleration that never brings the height down (not negative); the
//!   original does not either.
//! * [`state_from_buttons`] and [`state_from_flags`] are chains of `if` statements that each
//!   assign the state, in the original's order: a later test runs (and its up-calls are made) whatever
//!   the earlier ones gave.
//! * [`state_from_flags`] leaves flag `FALL_HANDLED` as it is for a player that is not stable.
//! * The yaw of [`yaw_to_view`] is 0 when the view and the player are on one vertical line (the
//!   callee stores 0 then).

use crate::actors::player::input::{Intent, MoveCheck};
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::state_machine::form_data::{
    AnimationTable, FormBounds, SpeedAnimation, death_track, falling_state, speed_animation,
    state_animation,
};
use crate::actors::player::{
    ControlLock, Player, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, PlayersState, StateTraits, TransformationId, TurnMode, YawUpdateMode,
};
use bt_core::math::angle::{pitch_and_yaw_between_points, yaw_towards_point};
use bt_core::math::vec3::{self, Vec3};
use bt_input::mapping::ControllerButton;
use bt_render::animation::AnimationEvaluator;

/// The flags of the block this module reads that `PlayerFlagId` has no name for (the numbers are the
/// original's; the names are this module's).
mod flag {
    use crate::actors::player::PlayerFlagId;

    /// A pending request of the time-out state (flag 6).
    pub const TIME_UP_PENDING: PlayerFlagId = PlayerFlagId(0x06);
    /// A held jiggy's dance is asked for (flag 7).
    pub const HELD_JIGGY_DANCE_PENDING: PlayerFlagId = PlayerFlagId(0x07);
    /// The jiggy dance is asked for (flag 0x1A).
    pub const JIGGY_DANCE_PENDING: PlayerFlagId = PlayerFlagId(0x1A);
    /// The turbo trainers' and the other shoes' touch (flags 0x37 and 0x38).
    pub const SHOES_B_PENDING: PlayerFlagId = PlayerFlagId(0x37);
    pub const SHOES_C_PENDING: PlayerFlagId = PlayerFlagId(0x38);
    /// The death's music has been started (flag 0x41).
    pub const DEATH_MUSIC_STARTED: PlayerFlagId = PlayerFlagId(0x41);
}

/// What the helpers ask other modules. Every method names its original; the world's implementation
/// forwards to the module's own trait (the input, the party, the camera, the music, the session,
/// the movement) or, for the states' entries, to the state's module.
pub trait HelperServices {
    /// `bakey_held`. Whether the button is down (`PlayerInputWorld::button_held`).
    fn button_held(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bakey_pressed`. Whether the button went down in this frame (`PlayerInputWorld::button_pressed`).
    fn button_pressed(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bainput_should_beak_barge`, `bainput_should_enter_first_person` (`PlayerInputWorld::wants`).
    fn wants(&mut self, player: PlayerSlot, intent: Intent) -> bool;
    /// `func_8008D370`, `func_8008D3B0`, `func_8008D568`, `func_8008D694`, `func_8008D1B0` (`PlayerInputWorld::move_ready`).
    fn move_ready(&mut self, player: PlayerSlot, which: MoveCheck) -> bool;
    /// `func_8008E23C`. Whether the party is split up (`PartyWorld::is_split_up`).
    fn is_split_up(&mut self) -> bool;
    /// `func_8009EA2C`. Whether Kazooie is a dragon (`LifecycleWorld::is_dragon_kazooie`).
    fn is_dragon_kazooie(&mut self) -> bool;
    /// `func_800D395C`. Whether the game runs a replay (`SessionWorld::in_replay_mode`).
    fn in_replay_mode(&mut self) -> bool;
    /// `func_800A4C48`, `func_800CA7E4`. The position of the player's camera view
    /// (`CameraWorld::player_view_position`).
    fn view_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `baphysics_set_type`. Sets the physics' mode (`MovementWorld::set_physics_mode`).
    fn set_physics_mode(&mut self, player: PlayerSlot, mode: PlayerPhysicsMode);
    /// `_bswalk_entrypoint_22`. The walk's animation for a speed (4d).
    fn walk_by_speed(&mut self, player: PlayerSlot, speed: f32);
    /// `_bsfirstp_entrypoint_25`. The first person's movement for a speed (4d).
    fn first_person_by_speed(&mut self, player: PlayerSlot, speed: f32);
    /// `_bsjig_entrypoint_4`. Tells the held jiggy's dance that it is cancelled (4d).
    fn jiggy_dance_cancel(&mut self, player: PlayerSlot);
    /// `func_800FC240`. Fades the music's tracks that are not the theme (`Music::fade_non_theme_tracks`
    /// with the owner 1).
    fn fade_other_tracks(&mut self, volume: i32, step: i32);
    /// `func_800FC660`. Starts a track with its own volume (`MusicWorld::start_track`).
    fn start_track(&mut self, track: i32);
    /// `func_800FE4E4`. Stops the theme (`MusicWorld::stop_theme`).
    fn stop_theme(&mut self);
    /// `func_800FCCD4`. Whether the track plays (`Music::is_track_playing`).
    fn track_is_playing(&mut self, track: i32) -> bool;
    /// `_badrone_entrypoint_24`, `_badrone_entrypoint_25`, `_badrone_entrypoint_28`. Asks the drone
    /// for a mode and hands out the drone state (`StateMachineWorld::drone_state`).
    fn request_drone(&mut self, player: PlayerSlot, request: DroneRequest<'_>) -> PlayerStateId;
}

/// helpers T1. +0x12C, 4 bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StateHelpers {
    /// +0x00: cleared by the init; no reader in the game.
    pub spare: u32,
}

/// The length of a step of [`fall_time`]: a sixtieth of a second.
const STEP: f32 = 1.0 / 60.0;

/// The time a body thrown up from `height` with `velocity` and `acceleration` needs to be at or
/// below `target_height` again, in steps of a sixtieth of a second.
///
/// Does not return for an acceleration that is not negative while the body is above the target.
#[doc(alias = "func_8009F3BC")]
pub fn fall_time(height: f32, target_height: f32, velocity: f32, acceleration: f32) -> f32 {
    let (mut time, mut height, mut velocity) = (0.0, height, velocity);
    while 0.0 < velocity || target_height < height {
        time += STEP;
        height += velocity * STEP;
        velocity += acceleration * STEP;
    }
    time
}

/// The state a falling player is put into, once: nothing if the flag `FALL_HANDLED` is set; else the
/// flag is set and the falling state of the player's transformation is handed out, unless the
/// player is in it already (`NONE`).
#[doc(alias = "func_8009F354")]
pub fn fall_state<W: FormBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    if !world
        .player(player)
        .flags
        .is_clear(PlayerFlagId::FALL_HANDLED)
    {
        return PlayerStateId::NONE;
    }
    world
        .player_mut(player)
        .flags
        .set(PlayerFlagId::FALL_HANDLED);
    let falling = falling_state(world, player);
    if falling == world.player(player).state.current {
        PlayerStateId::NONE
    } else {
        falling
    }
}

impl StateHelpers {
    /// Clears the block's word (`func_8009FE78`).
    #[doc(alias = "func_8009FE78")]
    pub fn reset(&mut self) {
        self.spare = 0;
    }
}

/// The yaw from the player to the position of its camera's view (`func_8009F308`); 0 for a view
/// straight above or below the player.
#[doc(alias = "func_8009F308")]
pub fn yaw_to_view<W: PlayersState + HelperServices>(world: &mut W, player: PlayerSlot) -> f32 {
    let position = world.player(player).position.get();
    let view = world.view_position(player);
    yaw_towards_point(&position, &view).unwrap_or(0.0)
}

/// The vector from the player to the position of its camera's view (`func_8009FBE8`; no caller in
/// the game).
#[doc(alias = "func_8009FBE8")]
pub fn offset_from_view<W: PlayersState + HelperServices>(
    world: &mut W,
    player: PlayerSlot,
) -> Vec3 {
    let position = world.player(player).position.get();
    let view = world.view_position(player);
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &view, &position);
    offset
}

/// The state a press of the jump button starts (`bs_getTypeOfJump`): the flap flip while the
/// button's held and the move is ready, the jump on a spring pad, the take-off where it is ready,
/// else the jump.
#[doc(alias = "bs_getTypeOfJump")]
pub fn jump_state<W: PlayersState + HelperServices>(
    world: &mut W,
    player: PlayerSlot,
) -> PlayerStateId {
    if world.button_held(player, ControllerButton::Z)
        && world.move_ready(player, MoveCheck::FlapFlip)
    {
        return PlayerStateId::FLAP_FLIP;
    }
    if !world
        .player(player)
        .flags
        .is_clear(PlayerFlagId::ON_SPRING_PAD)
    {
        return PlayerStateId::JUMP;
    }
    if world.move_ready(player, MoveCheck::TakeOff) {
        return PlayerStateId::TAKE_OFF;
    }
    PlayerStateId::JUMP
}

/// The state a press of the attack button starts (`func_800A055C` on the ground, `func_800A04F4`
/// in the air); `state` where none.
///
/// With the party split up both ask for the pack whack; together, on the ground the peck (the
/// flamethrower for a dragon Kazooie, else the claw swipe), in the air the twirl.
#[doc(alias = "func_800A055C")]
#[doc(alias = "func_800A04F4")]
pub fn attack_state<W: PlayersState + HelperServices>(
    world: &mut W,
    player: PlayerSlot,
    state: PlayerStateId,
    in_air: bool,
) -> PlayerStateId {
    if world.is_split_up() {
        if world.move_ready(player, MoveCheck::PackWhack) {
            PlayerStateId::PACK_WHACK
        } else {
            state
        }
    } else if !in_air {
        if world.move_ready(player, MoveCheck::StandingPeck) {
            if world.is_dragon_kazooie() {
                PlayerStateId::FLAMETHROWER
            } else {
                PlayerStateId::CLAW_SWIPE
            }
        } else {
            state
        }
    } else if world.move_ready(player, MoveCheck::Roll) {
        PlayerStateId::TWIRL
    } else {
        state
    }
}

/// The state the buttons ask for (`func_800A01F8`); `state` where none and while the fall's flag is
/// set. Each test runs whatever the earlier ones gave, the drone's requests are made on the way.
#[doc(alias = "func_800A01F8")]
pub fn state_from_buttons<W: PlayersState + HelperServices>(
    world: &mut W,
    player: PlayerSlot,
    state: PlayerStateId,
) -> PlayerStateId {
    let mut state = state;
    if !world
        .player(player)
        .flags
        .is_clear(PlayerFlagId::FALL_HANDLED)
    {
        return state;
    }
    if world.button_pressed(player, ControllerButton::A) {
        state = jump_state(world, player);
    }
    if world.button_pressed(player, ControllerButton::B) {
        state = attack_state(world, player, state, false);
    }
    if world.button_held(player, ControllerButton::Z) && world.wants(player, Intent::BeakBarge) {
        state = PlayerStateId::BEAK_BARGE;
    }
    if world.wants(player, Intent::EnterFirstPerson) {
        state = world.request_drone(player, DroneRequest::Look);
    }
    if world.player(player).slip_requested() {
        state = world.request_drone(player, DroneRequest::Slide);
    }
    state
}

/// The state the player's flags ask for once it is stable (`func_800A02DC`); `state` for a player
/// that is not stable (flag `FALL_HANDLED` is left as it is then), else the flag is cleared.
///
/// Each flag overrides the state of the earlier ones; the transformation's request clears its flag
/// by the drone's request.
#[doc(alias = "func_800A02DC")]
pub fn state_from_flags<W: PlayersState + HelperServices>(
    world: &mut W,
    player: PlayerSlot,
    state: PlayerStateId,
) -> PlayerStateId {
    let mut state = state;
    let kazooie_alone = world.player(player).common.transformation == TransformationId::KAZOOIE;
    if !world.player(player).is_stable() {
        return state;
    }
    let set = |world: &W, id: PlayerFlagId| world.player(player).flags.get(id) != 0;
    if set(world, PlayerFlagId::SQUASH_IMMUNE) {
        state = world.request_drone(player, DroneRequest::Transform);
    }
    if set(world, flag::JIGGY_DANCE_PENDING) {
        state = PlayerStateId::JIGGY_DANCE;
    }
    if set(world, PlayerFlagId::TOUCHING_WADING_BOOTS) {
        state = if kazooie_alone {
            PlayerStateId::KAZOOIE_WADING_BOOTS
        } else {
            PlayerStateId::WADING_BOOTS
        };
    }
    if set(world, PlayerFlagId::TOUCHING_TURBO_TRAINERS)
        || set(world, flag::SHOES_B_PENDING)
        || set(world, flag::SHOES_C_PENDING)
    {
        let table = &world.players().state_table;
        let trotting = world
            .player(player)
            .state
            .current_has(table, StateTraits::TALON_TROT);
        if !kazooie_alone && !trotting {
            state = PlayerStateId::TALON_TROT;
        }
    }
    if set(world, flag::TIME_UP_PENDING) {
        state = PlayerStateId::TIMEOUT;
    }
    if set(world, flag::HELD_JIGGY_DANCE_PENDING) {
        state = PlayerStateId::JIGGY_DANCE_HELD;
    }
    if set(world, PlayerFlagId::LOSE_BOGGY_RACE) {
        state = PlayerStateId::TIMEOUT;
    }
    world
        .player_mut(player)
        .flags
        .clear(PlayerFlagId::FALL_HANDLED);
    state
}

/// Lets the walk's chooser of the player's form run for its speed (`func_8009FF00`): the pair's
/// walk, or the first person's movement; nothing for a form without one.
#[doc(alias = "func_8009FF00")]
pub fn update_speed_animation<W: FormBounds + HelperServices>(world: &mut W, player: PlayerSlot) {
    let Some(chooser) = speed_animation(world, player) else {
        return;
    };
    let speed = world.player(player).physics.horizontal_speed();
    match chooser {
        SpeedAnimation::Walk => world.walk_by_speed(player, speed),
        SpeedAnimation::FirstPerson => world.first_person_by_speed(player, speed),
    }
}

/// Sets the animation's, the yaw's, the turn's and the physics' mode, in this order
/// (`func_8009FFD8`).
#[doc(alias = "func_8009FFD8")]
pub fn set_modes<W: PlayersState + HelperServices>(
    world: &mut W,
    player: PlayerSlot,
    animation: PlayerAnimUpdateMode,
    yaw: YawUpdateMode,
    turn: TurnMode,
    physics: PlayerPhysicsMode,
) {
    let block = world.player_mut(player);
    block.animation.set_update_mode(animation);
    block.yaw.set_update_mode(yaw);
    block.turn_control.set_mode(turn);
    world.set_physics_mode(player, physics);
}

/// Plays the animation of the look the player's form has, over its duration (`func_800A0110`; both
/// callers hand over the player's own controller).
#[doc(alias = "func_800A0110")]
pub fn apply_look_animation<W: FormBounds>(world: &mut W, player: PlayerSlot) {
    let look = state_animation(world, player, AnimationTable::Look);
    let controller = world.player_mut(player).animation.controller_mut();
    controller.set_animation_index(look.animation);
    controller.set_duration(look.duration);
}

/// Fades the other tracks out and starts a track (`func_800A0150`).
#[doc(alias = "func_800A0150")]
fn start_music_alone<W: HelperServices>(world: &mut W, track: i32) {
    world.fade_other_tracks(0, 0xFA0);
    world.start_track(track);
}

/// The music of a death (`func_800A0180`): in a replay the track unless it plays; else, once, the
/// track and the theme's end.
#[doc(alias = "func_800A0180")]
pub fn play_death_music<W: PlayersState + HelperServices>(world: &mut W, player: PlayerSlot) {
    let track = death_track();
    if world.in_replay_mode() {
        if !world.track_is_playing(track) {
            start_music_alone(world, track);
        }
    } else if world
        .player(player)
        .flags
        .is_clear(flag::DEATH_MUSIC_STARTED)
    {
        world
            .player_mut(player)
            .flags
            .set(flag::DEATH_MUSIC_STARTED);
        start_music_alone(world, track);
        world.stop_theme();
    }
}

/// Drops the pending request of a held jiggy's dance and tells the dance (`func_800A046C`);
/// nothing without the request. The fall's flag goes with it unless a time-out is asked for.
#[doc(alias = "func_800A046C")]
pub fn cancel_held_jiggy_dance<W: PlayersState + HelperServices>(
    world: &mut W,
    player: PlayerSlot,
) {
    let flags = &mut world.player_mut(player).flags;
    if flags.is_clear(flag::HELD_JIGGY_DANCE_PENDING) {
        return;
    }
    if !flags.is_clear(PlayerFlagId::FALL_HANDLED)
        && flags.is_clear(flag::TIME_UP_PENDING)
        && flags.is_clear(PlayerFlagId::LOSE_BOGGY_RACE)
    {
        flags.clear(PlayerFlagId::FALL_HANDLED);
    }
    flags.clear(flag::HELD_JIGGY_DANCE_PENDING);
    world.jiggy_dance_cancel(player);
    world.start_track(5);
}

impl<W: AnimationEvaluator> Player<W> {
    /// Plays the walk's animation at the speed range given (`func_8009FF44`): the animation is set
    /// and started only when it is not the one that plays; the update mode scales the duration with
    /// the horizontal speed, within the duration range of the code.
    #[doc(alias = "func_8009FF44")]
    pub fn start_walk_animation(
        &mut self,
        animation: i32,
        speed_low: f32,
        speed_high: f32,
        duration_slow: f32,
        duration_fast: f32,
    ) {
        let controller = self.animation.controller_mut();
        if controller.animation_id() != animation {
            controller.set_animation_index(animation as i16);
            controller.start();
        }
        self.animation
            .set_update_mode(PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED);
        self.animation.set_duration_range(0.2345, 3.9876);
        self.animation
            .set_speed_range(speed_low, speed_high, duration_slow, duration_fast);
    }

    /// Turns to the target of the control lock on top, if there is a lock with a target
    /// (`func_800A0024`).
    #[doc(alias = "func_800A0024")]
    pub fn face_control_lock_target(&mut self) {
        if self.control_locks.top() != ControlLock::NONE
            && let Some(target) = self.control_locks.target()
        {
            self.face_point(&target);
        }
    }

    /// Sets the ideal pitch (negated), the ideal yaw towards the point and the ideal roll to 0
    /// (`func_800A0064`).
    #[doc(alias = "func_800A0064")]
    pub fn face_point(&mut self, target: &Vec3) {
        let mut angles = Vec3::ZERO;
        pitch_and_yaw_between_points(&self.position.get(), target, &mut angles);
        self.pitch.set_ideal(-angles.x);
        self.yaw.set_ideal(angles.y);
        self.roll.set_ideal(0.0);
    }

    /// Sets the ideal yaw towards the point (`func_800A00CC`).
    #[doc(alias = "func_800A00CC")]
    pub fn turn_to_point(&mut self, target: &Vec3) {
        let mut angles = Vec3::ZERO;
        pitch_and_yaw_between_points(&self.position.get(), target, &mut angles);
        self.yaw.set_ideal(angles.y);
    }

    /// Sets the pitch and the roll to 0 and applies them (`func_800A042C`).
    #[doc(alias = "func_800A042C")]
    pub fn level_out(&mut self) {
        self.pitch.set_ideal(0.0);
        self.pitch.apply_ideal();
        self.roll.set_ideal(0.0);
        self.roll.apply_ideal();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_at_the_target_without_velocity_needs_no_time() {
        assert_eq!(fall_time(5.0, 5.0, 0.0, -10.0), 0.0);
        assert_eq!(fall_time(1.0, 5.0, -3.0, -10.0), 0.0);
    }

    #[test]
    fn a_dropped_body_falls_in_about_the_closed_time() {
        // 0.5 * 10 * t^2 = 5: one second, up to the step's error.
        let time = fall_time(5.0, 0.0, 0.0, -10.0);
        assert!((time - 1.0).abs() < 0.03, "{time}");
    }

    #[test]
    fn the_time_is_a_whole_number_of_steps() {
        let time = fall_time(10.0, 2.0, 4.0, -9.0);
        let steps = time / STEP;
        assert!((steps - steps.round()).abs() < 1e-2, "{steps}");
    }
}
