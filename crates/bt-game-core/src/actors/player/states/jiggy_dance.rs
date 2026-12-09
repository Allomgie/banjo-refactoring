//! `actors::player::states::jiggy_dance` (TU `bs/jig.c`, overlay `bsjig`): the dances of a collected jiggy.
//! Two states: the held dance (0x44), in which the player stands in the jiggy's dance while the jigsaw
//! actor (wave 5) dances with it, and the dance after it (0x34), a shorter celebration. Both open the
//! letterbox, take the state camera and keep the player's marker out of the collisions; both leave the
//! stage through the standing state. The held dance's update hands the follow-up to the next frame's
//! deferred call ([`follow_jiggy_dance`]), which tells the jigsaw actor to go on (signal 4).
//!
//! The scratch words belong to the held dance (word 0 the beats of the dance, word 1 whether another jiggy
//! of the world was collected, which sends the player on to the second dance) and to the second dance
//! (word 2: it was entered from the held dance; no function of the game reads it, it is kept as the scratch
//! persists).
//!
//! The up-calls into wave 5 are two narrow traits: [`JiggyDanceServices`] holds the jigsaw actor's signal
//! and the collected-jiggy count of a world (the collectibles' functions), and the rest of the callees of
//! other owners.
//!
//! Equivalence decisions:
//! - Both updates request the state last (after the beat, voice and deferral), the original's order: the real `bs_setState` runs the dance's exit (the marker back, the letterbox closing) and the next state's enter, which read the scratch words and the common state's jiggy, so no store is moved across it.
//! - `bsjig_entrypoint_4` (here [`cancel_jiggy_dance`]), `bsjig_entrypoint_2` and `bsjig_entrypoint_5`
//!   call the common state's jiggy without the player (K&R, the register still holds it); the port passes
//!   the player (the deferred call gets its slot from the deferral instead).
//! - The held enter passes `func_800FC660` a second argument the callee does not take; it is dropped.
//! - The common state's `dance_jiggy` word holds the jiggy's marker as its number plus one (0 none, the
//!   convention of the scratch handles); the enter reads through the marker without testing it (a missing
//!   jiggy panics, where the original reads through a null marker).
//! - The held dance's exit and the second dance's exit are copies in a different order (the held one
//!   cancels the signal first): two hooks.

use crate::actors::framework::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::player::appearance::animation::AnimationBounds;
use crate::actors::player::lifecycle::defer_call;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::{
    InterruptId, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    StateHook, StateScript, TurnMode, YawUpdateMode,
};
use bt_render::animation::controller::PlaybackType;

/// The animation of the held dance and its duration.
const HELD_ANIMATION: i32 = 0x2E;
const HELD_DURATION: f32 = 4.3;
/// The animation of the second dance and its duration.
const DANCE_ANIMATION: i32 = 0x282;
const DANCE_DURATION: f32 = 3.6;
/// The track the held dance starts and the one the second dance starts.
const HELD_TRACK: i32 = 5;
const DANCE_TRACK: i32 = 0x1B;
/// The camera type of the dances' state camera.
const DANCE_CAMERA: i32 = 9;
/// The step the letterbox opens and closes with.
const LETTERBOX_STEP: i32 = 2;
/// The voice that starts a dance.
const START_VOICE: i32 = 0x422;
/// The face's expression of the dances.
const DANCE_EXPRESSION: i32 = 1;
/// The flags the held enter clears and the one the second enter clears.
const HELD_PENDING_FLAG: PlayerFlagId = PlayerFlagId(0x07);
const FALL_HANDLED_FLAG: PlayerFlagId = PlayerFlagId(0x0F);
const DANCE_PENDING_FLAG: PlayerFlagId = PlayerFlagId(0x1A);
/// The marks of the held dance's animation, as fractions of the animation, and what each does.
const SQUAWK_MARK: f32 = 0.6502;
const BEAT_MARK: f32 = 0.835;
const BEAT_VOICE: i32 = 0x434;
const BEAT_PITCH: f32 = 1.3;
const FANFARE_MARK: f32 = 0.94;
/// The voice of the dances' high points and the volume of the second dance's.
const FANFARE_VOICE: i32 = 0x3EA;
const FANFARE_VOLUME: i32 = 30000;
/// The marks of the second dance's animation (the bits of the floats 0.59 and 0.84).
const SECOND_MARKS: [f32; 2] = [0.59, 0.84];
/// The signals the jigsaw actor takes: the dance starts, goes on, is cancelled.
const SIGNAL_START: i32 = 1;
const SIGNAL_GO_ON: i32 = 4;
const SIGNAL_CANCEL: i32 = 5;
/// The collectibles' category of the jiggies.
const JIGGY_CATEGORY: i32 = 1;
/// The interrupt the dances answer as a state does (the rest are deferred).
const ANSWERED_INTERRUPT: InterruptId = InterruptId(0x26);
/// The standing state.
const STAND_STATE: PlayerStateId = PlayerStateId(1);

/// What the dances ask of other owners' code: one method per original callee that is not a block of the
/// player (the verification adapter answers each by a stub at the callee's address). A narrow trait of this
/// unit; the signal and the count are the collectibles' (wave 5, the unit's R-up).
pub trait JiggyDanceServices {
    /// `func_8009FFD8`. Sets the animation's, the yaw's, the turn's and the physics' mode at once.
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
    /// `bs_setState`. Asks for a state; `NONE` stays.
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `func_80099B94`. The answer most states give to an interrupt.
    fn answer_interrupt(&mut self, player: PlayerSlot);
    /// `func_80099AA8`. The interrupt hook of the states that take none now.
    fn answer_interrupt_later(&mut self, player: PlayerSlot);
    /// `func_8009F308`. The yaw from the player to its camera's view.
    fn yaw_to_view(&mut self, player: PlayerSlot) -> f32;
    /// `D_8012762C`. The number of the world the player is in.
    fn current_world(&mut self) -> i32;
    /// `func_800D0018`. How many collectibles of a category the world has collected (wave 5, the
    /// collectibles).
    fn collected_in_world(&mut self, category: i32, world: i32) -> i32;
    /// `func_80106790`. The actor a marker belongs to.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `_chjigsawdance_entrypoint_1`. Signals the jigsaw actor of the dance (wave 5, the collectibles).
    fn signal_jiggy_dance(&mut self, jiggy: ActorIndex, signal: i32);
    /// `func_800FC660`. Starts a music track at its own volume.
    fn start_track(&mut self, track: i32);
    /// `func_800A4DFC`. Sets the player's state camera.
    fn set_state_camera(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800A4E30`. Clears the forced camera.
    fn clear_forced_camera(&mut self, player: PlayerSlot);
    /// `func_800A4C68`. The player's pane (the view the letterbox bars belong to).
    fn player_pane(&mut self, player: PlayerSlot) -> i32;
    /// `func_800C52F4`. Starts the letterbox opening on a pane in a number of steps.
    fn start_letterbox_opening(&mut self, pane: i32, step: i32);
    /// `func_800C53EC`. Starts the letterbox closing on a pane in a number of steps.
    fn start_letterbox_closing(&mut self, pane: i32, step: i32);
    /// `func_8009DE38`. A sound on the voice source at a pitch.
    fn play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_8009DF18`. A sound on the voice source at a pitch and a volume.
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009D874`. The squawk of the player's form.
    fn play_squawk(&mut self, player: PlayerSlot);
    /// `func_8008E944`. Takes the player's marker out of the collisions.
    fn disable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_8008E95C`. Puts the player's marker back into the collisions.
    fn enable_marker_collision(&mut self, player: PlayerSlot);
}

/// The bound of the dances' states: the animation and the dances' services.
pub trait JiggyDanceBounds: AnimationBounds + JiggyDanceServices {}

impl<W> JiggyDanceBounds for W where W: AnimationBounds + JiggyDanceServices {}

// ================================================================ the scratch

/// The beats of the held dance (word 0).
fn dance_beats(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

fn set_dance_beats(scratch: &mut StateScratch, beats: u32) {
    scratch.words[0] = beats;
}

/// Whether another jiggy of the world was collected, which sends the held dance on to the second (word 1).
fn dance_goes_on(scratch: &StateScratch) -> bool {
    scratch.words[1] != 0
}

fn set_dance_goes_on(scratch: &mut StateScratch, goes_on: bool) {
    scratch.words[1] = u32::from(goes_on);
}

/// Whether the second dance was entered from the held one (word 2).
fn set_dance_after_held(scratch: &mut StateScratch, after_held: bool) {
    scratch.words[2] = u32::from(after_held);
}

/// The marker of the jiggy the player dances with: the common state's word is the marker's number plus one,
/// 0 for none.
fn dance_marker<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot) -> Option<MarkerId> {
    match world.player(player).common.dance_jiggy() {
        0 => None,
        word => Some(MarkerId(
            u8::try_from(word - 1).expect("the jiggy's marker number is below 255"),
        )),
    }
}

/// Signals the jigsaw actor of the jiggy the player dances with.
///
/// # Panics
///
/// If the player dances with no jiggy: the original reads through the null marker.
fn signal_dance<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot, signal: i32) {
    let marker = dance_marker(world, player).expect("the player dances with a jiggy");
    let jiggy = world.actor_of_marker(marker);
    world.signal_jiggy_dance(jiggy, signal);
}

/// The row of a state: the exit, the enter, the update and the interrupt hook.
fn row<W>(
    script: StateScript,
    exit: StateHook<W>,
    enter: StateHook<W>,
    update: StateHook<W>,
    interrupt: StateHook<W>,
) -> Option<StateHook<W>> {
    match script {
        StateScript::Exit => Some(exit),
        StateScript::Enter => Some(enter),
        StateScript::Update => Some(update),
        StateScript::Interrupt => Some(interrupt),
    }
}

/// Whether the animation passed a mark in this frame (`anctrl_isAt`).
fn animation_passed<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot, mark: f32) -> bool {
    world.player(player).animation.controller().has_passed(mark)
}

/// The yaw the dances keep: towards the camera's view.
fn face_view<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot) {
    let yaw = world.yaw_to_view(player);
    world.player_mut(player).yaw.set_ideal(yaw);
}

/// The modes of both dances: the stage's, with the physics' mode 2.
fn set_dance_modes<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot) {
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
}

/// The enter's part both dances share after their animation: the state camera, the letterbox, the
/// expression and the start voice.
fn start_dance_show<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot) {
    world.set_state_camera(player, DANCE_CAMERA);
    let pane = world.player_pane(player);
    world.start_letterbox_opening(pane, LETTERBOX_STEP);
    world
        .player_mut(player)
        .appearance
        .set_expression(DANCE_EXPRESSION);
    world.play_voice(player, START_VOICE, 1.0);
}

/// The exit's part both dances share: the expression back, the forced camera off and the letterbox closing.
fn end_dance_show<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).appearance.set_expression(0);
    world.clear_forced_camera(player);
    let pane = world.player_pane(player);
    world.start_letterbox_closing(pane, LETTERBOX_STEP);
}

// ================================================================ the held dance (0x44)

/// Whether a state is the held dance (`bsjig_entrypoint_0`; no caller in the game, the overlay exports it).
#[doc(alias = "bsjig_entrypoint_0")]
pub fn is_jiggy_dance_held(state: PlayerStateId) -> bool {
    state == PlayerStateId::JIGGY_DANCE_HELD
}

/// The held dance's enter (`bsjig_entrypoint_1`): the dance animation once without a smooth start, the
/// camera's yaw, the modes, no speed, the collectibles' count (whether the second dance follows), the track,
/// the state camera and letterbox, the face and voice, the flags, the marker out of the collisions, and the
/// jigsaw actor's start signal.
#[doc(alias = "bsjig_entrypoint_1")]
pub fn jiggy_dance_held_enter<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(HELD_ANIMATION as i16);
    controller.set_duration(HELD_DURATION);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    face_view(world, player);
    set_dance_modes(world, player);
    world.player_mut(player).physics.set_target_speed(0.0);
    let level = world.current_world();
    let goes_on = world.collected_in_world(JIGGY_CATEGORY, level) != 0;
    set_dance_goes_on(&mut world.player_mut(player).scratch, goes_on);
    world.start_track(HELD_TRACK);
    start_dance_show(world, player);
    let flags = &mut world.player_mut(player).flags;
    flags.clear(HELD_PENDING_FLAG);
    flags.clear(FALL_HANDLED_FLAG);
    world.disable_marker_collision(player);
    signal_dance(world, player, SIGNAL_START);
    set_dance_beats(&mut world.player_mut(player).scratch, 0);
}

/// The jigsaw actor's follow-up, called once by the frame after the held dance's update
/// (`bsjig_entrypoint_2`): with a jiggy to dance with, the actor is told to go on. The slot arrives as the
/// deferral's argument \[D: the original takes it from a register\].
#[doc(alias = "bsjig_entrypoint_2")]
pub fn follow_jiggy_dance<W: JiggyDanceBounds>(world: &mut W, slot: i32) {
    let player = PlayerSlot(slot);
    if dance_marker(world, player).is_some() {
        signal_dance(world, player, SIGNAL_GO_ON);
    }
}

/// The held dance's update (`bsjig_entrypoint_3`): the camera's yaw, the squawk, the beat with its voice and
/// the fanfare as the animation passes their marks; the second dance (or the standing state, without
/// another collected jiggy) once the animation has stopped; the follow-up call deferred to the next frame.
#[doc(alias = "bsjig_entrypoint_3")]
pub fn jiggy_dance_held_update<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    face_view(world, player);
    if animation_passed(world, player, SQUAWK_MARK) {
        world.play_squawk(player);
    }
    if animation_passed(world, player, BEAT_MARK) {
        let scratch = &mut world.player_mut(player).scratch;
        let beats = dance_beats(scratch).wrapping_add(1);
        set_dance_beats(scratch, beats);
        world.play_voice(player, BEAT_VOICE, BEAT_PITCH);
    }
    if animation_passed(world, player, FANFARE_MARK) {
        world.play_voice(player, FANFARE_VOICE, 1.0);
    }
    if world.player(player).animation.controller().is_stopped() {
        next = if dance_goes_on(&world.player(player).scratch) {
            PlayerStateId::JIGGY_DANCE
        } else {
            STAND_STATE
        };
    }
    let own = world.player(player).slot.0;
    defer_call(world, player, follow_jiggy_dance::<W>, own);
    world.set_state(player, next);
}

/// Tells the jigsaw actor of the held jiggy that the dance is cancelled and lets the player go
/// (`bsjig_entrypoint_4`, a K&R definition: the common state's accessors are called without the player in
/// the original): with a jiggy to dance with, the signal 5 and no jiggy any more. What
/// `PlayerStatesWorld::jiggy_dance_cancel` (helper services of 4c-3) forwards to.
#[doc(alias = "bsjig_entrypoint_4")]
pub fn cancel_jiggy_dance<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot) {
    if dance_marker(world, player).is_some() {
        signal_dance(world, player, SIGNAL_CANCEL);
        world.player_mut(player).common.set_dance_jiggy(0);
    }
}

/// The held dance's exit (`bsjig_entrypoint_5`): the cancel signal, the face back, the forced camera off,
/// the letterbox closing, the marker back into the collisions and the control locks' announcement again.
#[doc(alias = "bsjig_entrypoint_5")]
pub fn jiggy_dance_held_exit<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot) {
    cancel_jiggy_dance(world, player);
    end_dance_show(world, player);
    world.enable_marker_collision(player);
    world.player_mut(player).control_locks.announce_again();
}

/// The held dance's row (`bsjig_entrypoint_6`): the exit, the enter, the update and the interrupt hook.
#[doc(alias = "bsjig_entrypoint_6")]
pub fn jiggy_dance_held_hook<W: JiggyDanceBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        jiggy_dance_held_exit,
        jiggy_dance_held_enter,
        jiggy_dance_held_update,
        jiggy_dance_interrupt,
    )
}

/// The dances' interrupt (`bsjig_entrypoint_7`): the code 0x26 is answered as a state does, every other is
/// deferred.
#[doc(alias = "bsjig_entrypoint_7")]
pub fn jiggy_dance_interrupt<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == ANSWERED_INTERRUPT {
        world.answer_interrupt(player);
    } else {
        world.answer_interrupt_later(player);
    }
}

// ================================================================ the second dance (0x34)

/// The second dance's enter (`bsjig_entrypoint_9`): whether the held dance came before, the pending flag
/// cleared, the animation once, the camera's yaw, the modes, no speed, the track, the state camera and
/// letterbox, the face and voice and the marker out of the collisions.
#[doc(alias = "bsjig_entrypoint_9")]
pub fn jiggy_dance_enter<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    let after_held = block.state.previous() == PlayerStateId::JIGGY_DANCE_HELD;
    set_dance_after_held(&mut block.scratch, after_held);
    block.flags.clear(DANCE_PENDING_FLAG);
    let settings = *world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(DANCE_ANIMATION as i16);
    controller.set_duration(DANCE_DURATION);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    face_view(world, player);
    set_dance_modes(world, player);
    world.player_mut(player).physics.set_target_speed(0.0);
    world.start_track(DANCE_TRACK);
    start_dance_show(world, player);
    world.disable_marker_collision(player);
}

/// The second dance's update (`bsjig_entrypoint_10`): the fanfare as the animation passes either of its two
/// marks; the standing state once it has stopped.
#[doc(alias = "bsjig_entrypoint_10")]
pub fn jiggy_dance_update<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if animation_passed(world, player, SECOND_MARKS[0])
        || animation_passed(world, player, SECOND_MARKS[1])
    {
        world.play_voice_with_volume(player, FANFARE_VOICE, 1.0, FANFARE_VOLUME);
    }
    if world.player(player).animation.controller().is_stopped() {
        next = STAND_STATE;
    }
    world.set_state(player, next);
}

/// The second dance's exit (`bsjig_entrypoint_8`): the marker back into the collisions, the face back, the
/// forced camera off, the letterbox closing and the control locks' announcement again.
#[doc(alias = "bsjig_entrypoint_8")]
pub fn jiggy_dance_exit<W: JiggyDanceBounds>(world: &mut W, player: PlayerSlot) {
    world.enable_marker_collision(player);
    end_dance_show(world, player);
    world.player_mut(player).control_locks.announce_again();
}

/// The second dance's row (`bsjig_entrypoint_11`): the exit, the enter, the update and the interrupt hook.
#[doc(alias = "bsjig_entrypoint_11")]
pub fn jiggy_dance_hook<W: JiggyDanceBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        jiggy_dance_exit,
        jiggy_dance_enter,
        jiggy_dance_update,
        jiggy_dance_interrupt,
    )
}

#[cfg(test)]
mod tests;
