//! Player states, interrupts, state timers and control masks (ARCHITECTURE
//! §4.2).
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player::state_machine` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

pub mod answers;
pub mod control_locks;
pub mod control_mask;
pub mod death_trigger;
pub mod drone;
pub mod form_data;
pub mod helpers;
pub mod interrupt;
pub mod requests;
pub mod state_memory;
pub mod state_timers;
pub mod timers;

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::ControlLock;
use crate::actors::player::InterruptId;
use crate::actors::player::InterruptReply;
use crate::actors::player::PlayerAnimUpdateMode;
use crate::actors::player::PlayerPhysicsMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayerStateId;
use crate::actors::player::StateHook;
use crate::actors::player::StateScript;
use crate::actors::player::StateTraits;
use crate::actors::player::StepTimerId;
use crate::actors::player::TransformationId;
use crate::actors::player::TurnMode;
use crate::actors::player::YawUpdateMode;
use bt_core::math::vec3::Vec3;

/// machine T1. +0x120, 0x14 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StateMachine {
    pub previous: PlayerStateId, // +0x00
    pub current: PlayerStateId,  // +0x04
    pub next: PlayerStateId,     // +0x08
    /// +0x0C: the code of the interrupt being delivered, its low 16 bits as stored \[O5\].
    pub interrupt: i16,
    pub reply: InterruptReply, // +0x0E
    /// +0x10: no function of the game reads or writes it (machine §3).
    pub unknown_10: u32,
}

/// T30. The words and floats a state keeps for itself (+0x15C to +0x177 of
/// the player) [O3: every state reads and writes the same bytes and a
/// change of state leaves them].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StateScratch {
    pub words: [u32; 4],
    pub floats: [f32; 3],
}

/// F2. The hooks of the states (`player::states` and the transformations,
/// 4d): the getter column of the state table. As `ActorWorld::kind_info`.
pub trait StateTableWorld: Sized {
    /// `func_8009CAAC`, `func_8009CAF8`, `func_8009CB90`, `func_8009CB44`. The hook of a state for a script (the row's getter, called with the script's number); `None` for a row without a getter or a getter that hands out NULL.
    fn state_hook(&mut self, state: PlayerStateId, script: StateScript) -> Option<StateHook<Self>>;
}

/// F8. `player::state_machine`.
pub trait StateMachineWorld {
    /// `bs_setState`. Nothing for `NONE`; else the current state's exit hook, the change (previous, current, next), the new state's enter hook.
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `func_8009E7C8`, `func_800F7B9C`. Delivers an interrupt to the current state's interrupt hook; the answer (`IGNORED` without a hook).
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply;
    /// `func_800F7C58`, `func_800F78C8`. `send_interrupt` with the first word set (the second original: the interrupt 0x17).
    fn send_interrupt_with_word(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        word: i32,
    ) -> InterruptReply;
    /// `func_800F7C0C`. With the first float set.
    fn send_interrupt_with_value(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        value: f32,
    ) -> InterruptReply;
    /// `func_800F7CF4`. With the position set.
    fn send_interrupt_at(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        position: &Vec3,
    ) -> InterruptReply;
    /// `func_800F7BC8`. With the marker set.
    fn send_interrupt_from(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        marker: Option<MarkerId>,
    ) -> InterruptReply;
    /// `func_8009989C`. Keeps an interrupt and its arguments for a later frame; nothing if it is queued already or the five entries are taken.
    fn queue_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId);
    /// `func_80099B94`. The answer most states give to an interrupt: a switch over about ninety codes that sets flags, changes health, asks the drone, and ends in a reply and a change of state.
    fn answer_interrupt(&mut self, player: PlayerSlot);
    /// `func_8009AB78`. The interrupt hook of the states that can carry: two codes of its own, else the held thing is let go and `answer_interrupt`.
    fn answer_interrupt_carrying(&mut self, player: PlayerSlot);
    /// `func_80099AA8`. The interrupt hook of the states that take none now: some codes are queued, some answered, the rest ignored.
    fn answer_interrupt_later(&mut self, player: PlayerSlot);
    /// `func_800F608C`. One of five ways to put the player into the state its transformation rests in (1: at once; 2 to 5: with an arrival of the handover set for the change).
    fn force_state(&mut self, player: PlayerSlot, way: i32);
    /// `func_800F521C`. The resting state, then `set_control_lock`.
    fn rest_and_lock(&mut self, player: PlayerSlot, lock: ControlLock);
    /// `func_800F7664`. The interrupt 0x7D with two words: an item and an amount for the player.
    fn give_item(&mut self, player: PlayerSlot, item: i32, amount: i32);
    /// `func_800F796C`, `func_800F798C`, `func_800F79DC`, `func_800F7A2C`. The interrupts 0x1F, 0x21 and 0x20: a hit of a kind that costs health, from nowhere (`HitSource::Unlocated { side }`, the side word of `func_800F798C`), from a marker, from a point; whether it was accepted (Q-4c3-4, APPLY_DECISIONS #4).
    fn hit(&mut self, player: PlayerSlot, kind: i32, from: HitSource<'_>) -> bool;
    /// `func_800F76B0`, `func_800F7700`. The interrupts 0x24 and 0x23: a push without damage, from a marker or a point; `push` takes only those two, the concrete `World` panics on `HitSource::Unlocated` (Q-4c3-4).
    fn push(&mut self, player: PlayerSlot, kind: i32, from: HitSource<'_>) -> bool;
    /// `func_800F7844`, `func_800F7750`, `func_800F77E8`, `func_800F7814`. The interrupts 0x2D and 0x98: thrown away from a point with two speeds.
    fn throw_from(
        &mut self,
        player: PlayerSlot,
        point: &Vec3,
        speed: f32,
        fall: f32,
        strong: bool,
    ) -> bool;
    /// `func_800F7A7C`. The interrupt 0x4E: a hit in a deathmatch (the shooter's word, a kind, the damage, a point).
    fn shoot(
        &mut self,
        player: PlayerSlot,
        shooter: i32,
        kind: i32,
        damage: i32,
        from: &Vec3,
    ) -> bool;
    /// `func_800F7DE8`. The interrupt 0x48 with a marker and a word; group 3 names it.
    fn interrupt_48(&mut self, player: PlayerSlot, marker: Option<MarkerId>, word: i32) -> bool;
    /// `func_800F8730`. The interrupt 0xA: become a transformation; if accepted and it differs, the map restarts as it.
    fn transform(&mut self, player: PlayerSlot, transformation: TransformationId) -> bool;
    /// `func_800F87A4`. As `PlayerWorld::held_item_ready`, for a slot.
    fn held_item_ready_of(&mut self, player: PlayerSlot) -> bool;
    /// `func_8009F354`. Marks the player as "falling handled" (flag 0xF) and hands out the state its transformation falls in, `NONE` if set already or in that state.
    fn fall_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `bs_getTypeOfJump`. The state a press of the jump button starts.
    fn jump_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `func_800A055C`, `func_800A04F4`. The state a press of the attack button starts on the ground, in the air; `state` if none.
    fn attack_state(
        &mut self,
        player: PlayerSlot,
        state: PlayerStateId,
        in_air: bool,
    ) -> PlayerStateId;
    /// `func_800A01F8`. The state the buttons ask for (jump, attack, beak barge, first person); `state` if none.
    fn state_from_buttons(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId;
    /// `func_800A02DC`. The state the player's flags ask for once it is stable; clears flag 0xF.
    fn state_from_flags(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId;
    /// `func_8009FFD8`. Sets the animation's, the yaw's, the turn's and the physics' mode at once.
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
    /// `func_80091EF0`. The player died: the death trigger fires now, or waits for the cutscene's end.
    fn signal_death(&mut self, player: PlayerSlot);
    /// `_badrone_entrypoint_14`, `_badrone_entrypoint_15`, `_badrone_entrypoint_16`. Makes the player walk to a point as a drone: at a speed, within a time, at a speed worked out as a time.
    fn walk_to(&mut self, player: PlayerSlot, target: &Vec3, pace: WalkPace);
    /// `_badrone_entrypoint_13`. Changes the target of a walk that runs.
    fn retarget_walk(&mut self, player: PlayerSlot, target: &Vec3);
    /// `_badrone_entrypoint_17` to `_badrone_entrypoint_29`. Asks the drone for a mode and hands out the drone state of the player's transformation; the modes with a value or a point take them. \[D\]
    fn drone_state(&mut self, player: PlayerSlot, request: DroneRequest<'_>) -> PlayerStateId;
    /// `_badata_entrypoint_20`, `_badata_entrypoint_26`. The state in which the player's transformation dies (one of two at random) or is hurt.
    fn death_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    fn hurt_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// The original's `bs_getCurrentState` (4c's `StateMachine::current`, group 3). Added by `rest_camera_player_control_a`
    /// (D-4b-5) for `g3/player_control.md`.
    fn current_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// The original's `func_8009CA70` (4c's `state_has`, group 3). Added by `rest_camera_player_control_a`
    /// (D-4b-5) for `g3/player_control.md`.
    fn state_has(&mut self, player: PlayerSlot, state: PlayerStateId, traits: StateTraits) -> bool;
    /// The original's `_batimer_get` (4c's `StepTimers::get`, group 3). Added by `rest_camera_player_control_a`
    /// (D-4b-5) for `g3/player_control.md`.
    fn step_timer(&mut self, player: PlayerSlot, timer: StepTimerId) -> f32;
    /// The original's `_batimer_set` (4c's `StepTimers::set`, group 3). Added by `rest_camera_player_control_a`
    /// (D-4b-5) for `g3/player_control.md`.
    fn set_step_timer(&mut self, player: PlayerSlot, timer: StepTimerId, value: f32);
    /// The original's `_batimer_decrement` (4c's `ba/timer`, group 3). Added by `rest_camera_player_control_a`
    /// (D-4b-5) for `g3/player_control.md`.
    fn decrement_step_timer(&mut self, player: PlayerSlot, timer: StepTimerId);
    /// Sets the first word of the player's interrupt block, the word a
    /// dialog's close hook hands over (`func_8009AD20`; 4c's
    /// `Interrupt::set_word`). `g4/dialog.md` F109, step `rest_dialog_b`,
    /// D-4b-5; owner: 4c group 3 (`interrupt`).
    fn set_dialog_value_a(&mut self, slot: PlayerSlot, value: i32);
    /// Sets the second word of the player's interrupt block
    /// (`func_8009AD2C`; 4c's `Interrupt::set_word`). `g4/dialog.md` F109,
    /// step `rest_dialog_b`, D-4b-5; owner: 4c group 3 (`interrupt`).
    fn set_dialog_value_b(&mut self, slot: PlayerSlot, value: i32);
}

/// A request to the drone state other than a walk (the thirteen request functions).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DroneRequest<'a> {
    Look,
    SuckedUnder,
    Transform,
    Vanish,
    Bitten,
    Dragged { to: &'a Vec3, kind: u8 },
    Slide,
    JumpTo(&'a Vec3),
    FiredTo(&'a Vec3),
    Bubbled { by: Option<MarkerId> },
    BubbledAgain,
    WaitForClockwork,
    FallToDeath,
}

/// Where a hit comes from: nowhere with the side word of `func_800F798C`, a marker, a point
/// (Q-4c3-4, APPLY_DECISIONS #4).
#[derive(Clone, Copy, Debug)]
pub enum HitSource<'a> {
    Unlocated { side: i32 },
    Marker(Option<MarkerId>),
    Point(&'a Vec3),
}

// ============================================================== drone.md: functions
/// What a walk request is paced by (`_badrone_entrypoint_14`, `_15`, `_16`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WalkPace {
    Speed(f32),
    Duration(f32),
    SpeedAsDuration(f32),
}
