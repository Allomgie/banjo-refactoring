//! `actors::player::states::split_up` (TU `bs/splitup.c`, overlay `bssplitup`): the split-up of Banjo and
//! Kazooie at a split pad, and the two recoils of the pair bumping into each other. Five states:
//! Banjo's split (0xB9: Banjo becomes the controlled character and the backpack closes), Kazooie's split
//! (0xBA: she jumps out of the backpack in three phases, walks to her pad and is parked there), the short
//! wait that hands control over (0xB8) and the two recoils (0x69 forward, 0x6A back), each pushing the
//! player 800 units a second along or against its yaw. This is the pad's split-up of `bs/splitup.c`; it
//! shares nothing with the dive's split-up of the underwater swim.
//!
//! Kazooie's phase is the scratch word 0: [`set_split_phase`] stores it first and then does what the phase
//! asks (1 the jump-out animation and its voice, 2 the walk to the nearest split pad within 800 units, 3
//! the physics' mode back to the walk). The states are interrupted by the shared deferring answer
//! (`func_80099AA8`, [`split_up_banjo_interrupt`] and its two siblings: one thin hook per row) or, in the
//! recoils, by the shared answer (`func_80099B94`, [`recoil_interrupt`]).
//!
//! Equivalence decisions:
//! - Every update requests the state last, after the control lock and the split's phase, the original's order: the real `bs_setState` runs the split's exit (the duo's state, the parking) and the next state's enter, which read the control locks and the phase word.
//! - The party and the dialog are other owners' code ([`SplitUpServices`], one method per original callee):
//!   the controlled character, the control lock, the duo's state, the parking and the first-time text.
//! - `func_8080012C_bssplitup` (K&R) finds up to two split pads and writes both results through one
//!   pointer, the second into the next word of the original's frame; the port asks for the first pad only,
//!   which is all the function reads, and panics when there is none (the original reads an unset local).
//! - Floats the original passes as the bits of an `int` (the wait's loop duration 5.5 and its timer 0.1) are
//!   passed as floats; the second recoil's update calls `baanim_isStopped` without the player (K&R) and
//!   the port passes it: the two updates and the two exits are duplicates, one function each with both
//!   aliases.

use crate::actors::player::appearance::animation::AnimationBounds;
use crate::actors::player::movement::modes::goto::start_goto;
use crate::actors::player::movement::physics::set_physics_mode;
use crate::actors::player::{
    ControlLock, DuoState, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    StateHook, StateScript, StepTimerId, TransformationId, TurnMode, YawUpdateMode,
};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::Vec3;

impl PlayerStateId {
    /// The wait that hands control over (row 0xB8).
    pub const SPLIT_UP_HANDOVER: Self = Self(0xB8);
    /// Banjo's split (row 0xB9).
    pub const SPLIT_UP_BANJO: Self = Self(0xB9);
    /// Kazooie's split (row 0xBA).
    pub const SPLIT_UP_KAZOOIE: Self = Self(0xBA);
    /// The recoil forward (row 0x69).
    pub const SPLIT_UP_RECOIL_FORWARD: Self = Self(0x69);
    /// The recoil back (row 0x6A).
    pub const SPLIT_UP_RECOIL_BACK: Self = Self(0x6A);
}

/// The transformation Banjo's split makes the player (Banjo alone, id 0xA) and Kazooie's (id 0xB).
const BANJO: TransformationId = TransformationId(0xA);
const KAZOOIE: TransformationId = TransformationId(0xB);
/// The backpack's pose of the split (the pack closed).
const CLOSED_BACKPACK_POSE: u32 = 3;
/// The animation of Banjo's split and its duration.
const BANJO_SPLIT_ANIMATION: i32 = 0xA2;
const SPLIT_DURATION: f32 = 2.2;
/// The animation of Kazooie's jump out (phase 1) and the voice and volume that go with it.
const KAZOOIE_JUMP_ANIMATION: i32 = 0xA3;
const KAZOOIE_VOICE: i32 = 0x4592;
const SPLIT_VOLUME: i32 = 28000;
/// The pad Kazooie walks to: its actor id, how far she looks for it.
const SPLIT_PAD_ID: i32 = 0x156;
const SPLIT_PAD_RADIUS: f32 = 800.0;
/// The animation time Kazooie's walk to the pad ends at.
const WALK_END_TIME: f32 = 0.51;
/// The marks of Kazooie's animation that start the next phase.
const PHASE_2_MARK: f32 = 0.05;
const PHASE_3_MARK: f32 = 0.51;
/// The state after Kazooie's split, and the control lock that hands control over.
const AFTER_KAZOOIE_STATE: PlayerStateId = PlayerStateId(0xBB);
const HANDOVER_LOCK: ControlLock = ControlLock(2);
/// The state a state of the split-up ends in (standing).
const STAND_STATE: PlayerStateId = PlayerStateId(1);
/// The state the party's removal asks for: no first-time text is shown when leaving to it.
const REMOVED_STATE: PlayerStateId = PlayerStateId(0x5A);
/// The first-time text of the split-up and the transformation it is for.
const SPLIT_TEXT: i32 = 0x4F5;
const SPLIT_TEXT_FOR: i32 = 0xC;
/// The duo's state of the split pair.
const SPLIT_DUO_STATE: DuoState = DuoState(3);
/// The wait's animation, its duration, the step timer and the time it runs.
const WAIT_ANIMATION: i32 = 0x6F;
const WAIT_DURATION: f32 = 5.5;
const WAIT_TIMER: StepTimerId = StepTimerId(0);
const WAIT_SECONDS: f32 = 0.1;
/// The recoils' animations, duration, speed and voice.
const RECOIL_BACK_ANIMATION: i32 = 0x296;
const RECOIL_FORWARD_ANIMATION: i32 = 0x292;
const RECOIL_DURATION: f32 = 0.8;
const RECOIL_SPEED: f32 = 800.0;
const RECOIL_VOICE: i32 = 0x3EA;
const RECOIL_EXPRESSION: i32 = 1;

/// What the split-up asks of other owners' code: one method per original callee that is not a block of the
/// player (the verification adapter answers each by a stub at the callee's address). A narrow trait of this
/// unit.
pub trait SplitUpServices {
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
    /// `func_800A3410`. Makes the player a transformation.
    fn set_transformation(&mut self, player: PlayerSlot, transformation: TransformationId);
    /// `func_80092778`. Loads the model of the player's transformation again.
    fn reload_model(&mut self, player: PlayerSlot);
    /// `func_800F54E4`. The slot of the main player (the controlled character).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F457C`. Pushes a control lock on the player.
    fn set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock);
    /// `_baduo_entrypoint_7`. Sets the pair's state and does what entering it asks for.
    fn set_duo_state(&mut self, player: PlayerSlot, state: DuoState);
    /// `_baduo_entrypoint_16`. The player splits up with the partner.
    fn split_up(&mut self, player: PlayerSlot);
    /// `func_800F8EE4`. Parks the player of a slot.
    fn park_member(&mut self, player: PlayerSlot);
    /// `func_800F9098`. Keeps where Banjo (or Kazooie) is left, in this map.
    fn leave_at(&mut self, who: TransformationId, point: &Vec3);
    /// `_subaddiefind_entrypoint_5` over the pad actor's id and `func_800EEB40`: the position of the first of
    /// the (at most two) split pads within a radius of a point, `None` for no pad.
    fn find_split_pad(&mut self, actor_id: i32, centre: &Vec3, radius: f32) -> Option<Vec3>;
    /// `_sudialog_entrypoint_0`. Shows a first-time text once.
    fn show_first_time_text(&mut self, text: i32, transformation: i32);
    /// `func_8009DF18`. A sound on the voice source at a pitch and a volume.
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `_bapackctrl_entrypoint_5`. Sets how the backpack hangs (0 to 5).
    fn set_backpack_pose(&mut self, player: PlayerSlot, mode: u32);
}

/// The bound of the split-up's states: the animation and the split-up's services.
pub trait SplitUpBounds: AnimationBounds + SplitUpServices {}

impl<W> SplitUpBounds for W where W: AnimationBounds + SplitUpServices {}

/// Kazooie's phase (word 0).
fn split_phase(scratch: &crate::actors::player::state_machine::StateScratch) -> u32 {
    scratch.words[0]
}

fn set_split_phase_word(
    scratch: &mut crate::actors::player::state_machine::StateScratch,
    phase: u32,
) {
    scratch.words[0] = phase;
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

/// The modes every state of the split-up sets after its animation.
fn set_split_modes<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
}

/// Stops the player: no target velocity and no velocity.
fn stop_moving<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    let physics = &mut world.player_mut(player).physics;
    physics.set_target_velocity(None);
    physics.set_velocity(None);
}

/// The control lock that hands control over when the player is not the controlled character.
fn hand_over_control<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    let own = world.player(player).slot;
    if world.main_player() != own {
        world.set_control_lock(player, HANDOVER_LOCK);
    }
}

/// The interrupt of the three states that take none now (`func_80099AA8`).
fn defer_interrupt<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt_later(player);
}

// ================================================================== Banjo's split (0xB9)

/// Banjo's split enter (`bssplitup_entrypoint_0`): Banjo is the controlled character, the backpack closes,
/// the split animation plays once, and the player stands still.
#[doc(alias = "bssplitup_entrypoint_0")]
pub fn split_up_banjo_enter<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    world.set_transformation(player, BANJO);
    world.set_backpack_pose(player, CLOSED_BACKPACK_POSE);
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_once_smooth(
        &settings,
        BANJO_SPLIT_ANIMATION,
        SPLIT_DURATION,
    );
    set_split_modes(world, player);
    stop_moving(world, player);
}

/// Banjo's split update (`bssplitup_entrypoint_1`): the standing state once the animation has stopped,
/// with the control locked for a player that is not the controlled character.
#[doc(alias = "bssplitup_entrypoint_1")]
pub fn split_up_banjo_update<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.controller().is_stopped() {
        next = STAND_STATE;
        hand_over_control(world, player);
    }
    world.set_state(player, next);
}

/// Banjo's split exit (`bssplitup_entrypoint_2`): the duo's state, and the first-time text unless the
/// player leaves for the removed state.
#[doc(alias = "bssplitup_entrypoint_2")]
pub fn split_up_banjo_exit<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    world.set_duo_state(player, SPLIT_DUO_STATE);
    if world.player(player).state.next != REMOVED_STATE {
        world.show_first_time_text(SPLIT_TEXT, SPLIT_TEXT_FOR);
    }
}

/// Banjo's split interrupt (`func_80099AA8`): the deferring answer.
#[doc(alias = "func_80099AA8")]
pub fn split_up_banjo_interrupt<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    defer_interrupt(world, player);
}

/// Banjo's split row (`bssplitup_entrypoint_3`): the exit, the enter, the update and the interrupt hook.
#[doc(alias = "bssplitup_entrypoint_3")]
pub fn split_up_banjo_hook<W: SplitUpBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        split_up_banjo_exit,
        split_up_banjo_enter,
        split_up_banjo_update,
        split_up_banjo_interrupt,
    )
}

// ================================================================== Kazooie's split (0xBA)

/// Kazooie's phase setter (`func_8080012C_bssplitup`, K&R): stores the phase first, then 1 plays the jump-out
/// and its voice, 2 starts her walk to the nearest split pad within 800 units (a timed goto that ends at the
/// animation's 0.51 mark) and keeps her place, 3 puts the physics back to the walk; other phases store only.
///
/// # Panics
///
/// In phase 2 with no split pad near: the original reads an unset local.
#[doc(alias = "func_8080012C_bssplitup")]
pub fn set_split_phase<W: SplitUpBounds>(world: &mut W, player: PlayerSlot, phase: u32) {
    set_split_phase_word(&mut world.player_mut(player).scratch, phase);
    match phase {
        1 => {
            let settings = *world.animation_settings();
            world.player_mut(player).animation.play_once_smooth(
                &settings,
                KAZOOIE_JUMP_ANIMATION,
                SPLIT_DURATION,
            );
            set_split_modes(world, player);
            stop_moving(world, player);
            world.play_voice_with_volume(player, KAZOOIE_VOICE, 1.0, SPLIT_VOLUME);
        }
        2 => {
            let centre = world.player(player).position.get();
            let pad = world
                .find_split_pad(SPLIT_PAD_ID, &centre, SPLIT_PAD_RADIUS)
                .expect("a split pad is near the player");
            let timer = world
                .player(player)
                .animation
                .controller()
                .animation_timer();
            let goto = &mut world.player_mut(player).physics.goto;
            goto.reset();
            goto.set_destination(&pad);
            goto.set_duration((WALK_END_TIME - timer) * SPLIT_DURATION);
            start_goto(world, player);
            world.leave_at(KAZOOIE, &pad);
        }
        3 => set_physics_mode(world, player, PlayerPhysicsMode(2)),
        _ => {}
    }
}

/// Kazooie's split enter (`bssplitup_entrypoint_4`): Kazooie is the controlled character, her bytes at +0x54
/// are cleared, the model is loaded again, the stick has three zones, and the first phase starts.
#[doc(alias = "bssplitup_entrypoint_4")]
pub fn split_up_kazooie_enter<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    world.set_transformation(player, KAZOOIE);
    world.player_mut(player).common.set_push_switches(0, 0);
    world.reload_model(player);
    let block = world.player_mut(player);
    block.stick.set_three_zones();
    set_split_phase_word(&mut block.scratch, 0);
    set_split_phase(world, player, 1);
}

/// Kazooie's split update (`bssplitup_entrypoint_5`): phase 1 goes on to phase 2 at the animation's 0.05
/// mark, phase 2 to phase 3 at 0.51; once the animation has stopped, the state after (0xBB), with the control
/// locked for a player that is not the controlled character.
#[doc(alias = "bssplitup_entrypoint_5")]
pub fn split_up_kazooie_update<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    match split_phase(&world.player(player).scratch) {
        1 if world
            .player(player)
            .animation
            .controller()
            .has_passed(PHASE_2_MARK) =>
        {
            set_split_phase(world, player, 2);
        }
        2 if world
            .player(player)
            .animation
            .controller()
            .has_passed(PHASE_3_MARK) =>
        {
            set_split_phase(world, player, 3);
        }
        _ => {}
    }
    if world.player(player).animation.controller().is_stopped() {
        next = AFTER_KAZOOIE_STATE;
        hand_over_control(world, player);
    }
    world.set_state(player, next);
}

/// Kazooie's split exit (`bssplitup_entrypoint_6`): the duo's state, and the player is parked.
#[doc(alias = "bssplitup_entrypoint_6")]
pub fn split_up_kazooie_exit<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    world.set_duo_state(player, SPLIT_DUO_STATE);
    let own = world.player(player).slot;
    world.park_member(own);
}

/// Kazooie's split interrupt (`func_80099AA8`): the deferring answer.
#[doc(alias = "func_80099AA8")]
pub fn split_up_kazooie_interrupt<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    defer_interrupt(world, player);
}

/// Kazooie's split row (`bssplitup_entrypoint_7`): the exit, the enter, the update and the interrupt hook.
#[doc(alias = "bssplitup_entrypoint_7")]
pub fn split_up_kazooie_hook<W: SplitUpBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        split_up_kazooie_exit,
        split_up_kazooie_enter,
        split_up_kazooie_update,
        split_up_kazooie_interrupt,
    )
}

// ================================================================== the hand-over wait (0xB8)

/// The wait's enter (`bssplitup_entrypoint_8`): the loop, the modes, no velocity and the step timer 0 at a
/// tenth of a second.
#[doc(alias = "bssplitup_entrypoint_8")]
pub fn split_up_handover_enter<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, WAIT_ANIMATION, WAIT_DURATION);
    set_split_modes(world, player);
    stop_moving(world, player);
    world
        .player_mut(player)
        .step_timers
        .set(WAIT_TIMER, WAIT_SECONDS);
}

/// The wait's update (`bssplitup_entrypoint_9`): once the timer has run down, the player splits up with the
/// partner and goes to Banjo's split.
#[doc(alias = "bssplitup_entrypoint_9")]
pub fn split_up_handover_update<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let delta = world.frame_delta();
    if world
        .player_mut(player)
        .step_timers
        .count_down(WAIT_TIMER, delta)
    {
        world.split_up(player);
        next = PlayerStateId::SPLIT_UP_BANJO;
    }
    world.set_state(player, next);
}

/// The wait's exit (`bssplitup_entrypoint_10`): nothing.
#[doc(alias = "bssplitup_entrypoint_10")]
pub fn split_up_handover_exit<W: SplitUpBounds>(_world: &mut W, _player: PlayerSlot) {}

/// The wait's interrupt (`func_80099AA8`): the deferring answer.
#[doc(alias = "func_80099AA8")]
pub fn split_up_handover_interrupt<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    defer_interrupt(world, player);
}

/// The wait's row (`bssplitup_entrypoint_11`): the exit, the enter, the update and the interrupt hook.
#[doc(alias = "bssplitup_entrypoint_11")]
pub fn split_up_handover_hook<W: SplitUpBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        split_up_handover_exit,
        split_up_handover_enter,
        split_up_handover_update,
        split_up_handover_interrupt,
    )
}

// ================================================================== the recoils (0x6A back, 0x69 forward)

/// The enter both recoils share: the animation once, the modes, no target velocity, the push of 800 units a
/// second (along the yaw turned half a turn for the back recoil, along the yaw for the forward one), the
/// expression and the voice.
fn start_recoil<W: SplitUpBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    backwards: bool,
) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once(&settings, animation, RECOIL_DURATION);
    set_split_modes(world, player);
    let block = world.player_mut(player);
    block.physics.set_target_velocity(None);
    let yaw = block.yaw.get();
    let push_yaw = if backwards {
        normalize_degrees(yaw + 180.0)
    } else {
        yaw
    };
    block
        .physics
        .set_horizontal_velocity(push_yaw, RECOIL_SPEED);
    block.appearance.set_expression(RECOIL_EXPRESSION);
    world.play_voice_with_volume(player, RECOIL_VOICE, 1.0, SPLIT_VOLUME);
}

/// The back recoil's enter (`bssplitup_entrypoint_12`).
#[doc(alias = "bssplitup_entrypoint_12")]
pub fn recoil_back_enter<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    start_recoil(world, player, RECOIL_BACK_ANIMATION, true);
}

/// The forward recoil's enter (`bssplitup_entrypoint_16`).
#[doc(alias = "bssplitup_entrypoint_16")]
pub fn recoil_forward_enter<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    start_recoil(world, player, RECOIL_FORWARD_ANIMATION, false);
}

/// The recoils' update (`bssplitup_entrypoint_13`, `bssplitup_entrypoint_17`): the standing state once the
/// animation has stopped.
#[doc(alias = "bssplitup_entrypoint_13")]
#[doc(alias = "bssplitup_entrypoint_17")]
pub fn recoil_update<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    let next = if world.player(player).animation.controller().is_stopped() {
        STAND_STATE
    } else {
        PlayerStateId::NONE
    };
    world.set_state(player, next);
}

/// The recoils' exit (`bssplitup_entrypoint_14`, `bssplitup_entrypoint_18`): the expression back.
#[doc(alias = "bssplitup_entrypoint_14")]
#[doc(alias = "bssplitup_entrypoint_18")]
pub fn recoil_exit<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).appearance.set_expression(0);
}

/// The recoils' interrupt (`func_80099B94`): the shared answer.
#[doc(alias = "func_80099B94")]
pub fn recoil_interrupt<W: SplitUpBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt(player);
}

/// The back recoil's row (`bssplitup_entrypoint_15`): the exit, the enter, the update and the interrupt hook.
#[doc(alias = "bssplitup_entrypoint_15")]
pub fn recoil_back_hook<W: SplitUpBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        recoil_exit,
        recoil_back_enter,
        recoil_update,
        recoil_interrupt,
    )
}

/// The forward recoil's row (`bssplitup_entrypoint_19`): the exit, the enter, the update and the interrupt
/// hook.
#[doc(alias = "bssplitup_entrypoint_19")]
pub fn recoil_forward_hook<W: SplitUpBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        recoil_exit,
        recoil_forward_enter,
        recoil_update,
        recoil_interrupt,
    )
}

#[cfg(test)]
mod tests;
