//! Player states, interrupts, state timers and control masks (ARCHITECTURE §4.2).
//!
//! The state machine's block ([`StateMachine`], +0x120 of a player) and the state table
//! (`D_80117F30`, ROM content: [`Players::state_table`](crate::actors::player::Players), 12 bytes a
//! row). Wave 4c step K0-a ports the readers: [`StateMachine::current`] (`bs_getCurrentState`),
//! [`StateMachine::interrupt`] (`func_8009E6EC`), [`StateMachine::set_reply`] (`func_8009E830`),
//! [`state_has`] (`func_8009CA70`) and [`state_class`] (`func_8009CBDC`). The getters of the table
//! (`func_8009CAAC`, `func_8009CAF8`, `func_8009CB44`, `func_8009CB90`) are
//! [`StateTableWorld::state_hook`]: 4d's `match` over the state holds them, so 4c has no body for
//! them (Q-4c3-10). `bs_setState`, the interrupt's sender and the drivers are later steps.
//!
//! Equivalence decisions:
//!
//! * A state beyond the table panics (Q-4c3-6): the original reads beside the table.
//! * `func_8009E6EC` returns the halfword sign-extended: [`InterruptId`] holds the `i32`.
//! * `func_8009E830` keeps the low 16 bits of its argument; the port takes the typed
//!   [`InterruptReply`] (O5: its 44 callers pass a literal 1 or 2).
//!
//! The module files below are listed under `bt_game::actors::player::state_machine` in
//! `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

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
use crate::actors::player::PlayersState;
use crate::actors::player::StateClass;
use crate::actors::player::StateHook;
use crate::actors::player::StateRow;
use crate::actors::player::StateScript;
use crate::actors::player::StateTraits;
use crate::actors::player::StepTimerId;
use crate::actors::player::TransformationId;
use crate::actors::player::TurnMode;
use crate::actors::player::YawUpdateMode;
use bt_core::math::vec3::Vec3;

/// machine T1. +0x120, 0x14 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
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

impl StateMachine {
    /// The state the player is in (`bs_getCurrentState`).
    #[doc(alias = "bs_getCurrentState")]
    pub fn current(&self) -> PlayerStateId {
        self.current
    }

    /// The state the player is changing to (`bs_getNextState`; none when no change is under way).
    #[doc(alias = "bs_getNextState")]
    pub fn next(&self) -> PlayerStateId {
        self.next
    }

    /// The state the player was in (`bs_getPreviousState`).
    #[doc(alias = "bs_getPreviousState")]
    pub fn previous(&self) -> PlayerStateId {
        self.previous
    }

    /// Clears the three state ids (`func_8009E7AC`, the lifecycle's init step): the interrupt, the
    /// reply and the word at +0x10 keep what they hold.
    #[doc(alias = "func_8009E7AC")]
    pub fn reset(&mut self) {
        self.previous = PlayerStateId::NONE;
        self.current = PlayerStateId::NONE;
        self.next = PlayerStateId::NONE;
    }

    /// The code of the interrupt being delivered (`func_8009E6EC`: the stored halfword,
    /// sign-extended).
    #[doc(alias = "func_8009E6EC")]
    pub fn interrupt(&self) -> InterruptId {
        InterruptId(i32::from(self.interrupt))
    }

    /// Stores what the state answered to the interrupt being delivered (`func_8009E830`; its 44
    /// callers pass a literal 1 or 2).
    #[doc(alias = "func_8009E830")]
    pub fn set_reply(&mut self, reply: InterruptReply) {
        self.reply = reply;
    }

    /// Whether the current state's row has any bit of `traits` (`func_8009E674`; the original
    /// is declared `int` without a `return` and hands the callee's answer through).
    #[doc(alias = "func_8009E674")]
    pub fn current_has(&self, table: &[StateRow], traits: StateTraits) -> bool {
        state_has(table, self.current, traits)
    }

    /// As [`StateMachine::current_has`] for the state the player is changing to
    /// (`func_8009E69C`).
    #[doc(alias = "func_8009E69C")]
    pub fn next_has(&self, table: &[StateRow], traits: StateTraits) -> bool {
        state_has(table, self.next, traits)
    }

    /// As [`StateMachine::current_has`] for the state the player was in (`func_8009E6C4`).
    #[doc(alias = "func_8009E6C4")]
    pub fn previous_has(&self, table: &[StateRow], traits: StateTraits) -> bool {
        state_has(table, self.previous, traits)
    }

    /// Whether the current state's class is `class` (`func_8009E71C`; the original compares the
    /// row's halfword with an `int`, so a class outside the halfword never matches: the port's
    /// class is the halfword).
    #[doc(alias = "func_8009E71C")]
    pub fn current_is(&self, table: &[StateRow], class: StateClass) -> bool {
        state_class(table, self.current) == class
    }

    /// As [`StateMachine::current_is`] for the state the player is changing to
    /// (`func_8009E74C`).
    #[doc(alias = "func_8009E74C")]
    pub fn next_is(&self, table: &[StateRow], class: StateClass) -> bool {
        state_class(table, self.next) == class
    }

    /// As [`StateMachine::current_is`] for the state the player was in (`func_8009E77C`).
    #[doc(alias = "func_8009E77C")]
    pub fn previous_is(&self, table: &[StateRow], class: StateClass) -> bool {
        state_class(table, self.previous) == class
    }
}

/// The row of the state table for `state`; panics for a state beyond the table, where the
/// original reads beside it (Q-4c3-6).
fn state_row(table: &[StateRow], state: PlayerStateId) -> &StateRow {
    usize::try_from(state.0)
        .ok()
        .and_then(|index| table.get(index))
        .unwrap_or_else(|| {
            panic!(
                "state {} is beyond the state table of {} rows",
                state.0,
                table.len()
            )
        })
}

/// Whether any bit of `traits` is set in the state's row (`func_8009CA70`).
#[doc(alias = "func_8009CA70")]
pub fn state_has(table: &[StateRow], state: PlayerStateId, traits: StateTraits) -> bool {
    state_row(table, state).traits.has(traits)
}

/// The class of a state (`func_8009CBDC`: the row's halfword).
#[doc(alias = "func_8009CBDC")]
pub fn state_class(table: &[StateRow], state: PlayerStateId) -> StateClass {
    state_row(table, state).class
}

/// Calls the hook of the player's current state for a script (the call of `bs_setState` and
/// `func_8009E7C8`): the original asks the table's getter, and if it hands out a hook asks it
/// again and calls what the second answer gives. Two up-calls, as the stub log of the
/// oracle holds both.
fn call_hook<W: PlayersState + StateTableWorld>(
    world: &mut W,
    player: PlayerSlot,
    script: StateScript,
) {
    let state = world.player(player).state.current;
    if world.state_hook(state, script).is_some() {
        let hook = world
            .state_hook(state, script)
            .expect("the getter of a state hands out the same hook twice");
        hook(world, player);
    }
}

/// Changes the player's state (`bs_setState`): nothing for [`PlayerStateId::NONE`]; else the
/// exit hook of the current state, the change (the previous state, the current one, no next),
/// the enter hook of the new state. A hook may change the state again: the stores after the exit
/// hook read the block again (the inner call has cleared `next`, which then becomes the current
/// state).
#[doc(alias = "bs_setState")]
pub fn set_state<W: PlayersState + StateTableWorld>(
    world: &mut W,
    player: PlayerSlot,
    state: PlayerStateId,
) {
    if state.is_none() {
        return;
    }
    world.player_mut(player).state.next = state;
    call_hook(world, player, StateScript::Exit);
    let machine = &mut world.player_mut(player).state;
    machine.previous = machine.current;
    machine.current = machine.next;
    machine.next = PlayerStateId::NONE;
    call_hook(world, player, StateScript::Enter);
}

/// Delivers an interrupt to the player's state (`func_8009E7C8`): the code (its low 16 bits) and
/// the reply 1 are stored, the current state's interrupt hook runs if there is one, and the
/// reply the block holds then is the answer.
#[doc(alias = "func_8009E7C8")]
#[doc(alias = "func_800F7B9C")]
pub fn send_interrupt<W: PlayersState + StateTableWorld>(
    world: &mut W,
    player: PlayerSlot,
    interrupt: InterruptId,
) -> InterruptReply {
    let machine = &mut world.player_mut(player).state;
    machine.interrupt = interrupt.0 as i16;
    machine.reply = InterruptReply::IGNORED;
    call_hook(world, player, StateScript::Interrupt);
    world.player(player).state.reply
}

/// Runs the update hook of the player's current state (`func_8009E83C`, the lifecycle's update):
/// the getter is asked once, and the hook it hands out, if there is one, is called.
#[doc(alias = "func_8009E83C")]
pub fn update_state<W: PlayersState + StateTableWorld>(world: &mut W, player: PlayerSlot) {
    let state = world.player(player).state.current;
    if let Some(hook) = world.state_hook(state, StateScript::Update) {
        hook(world, player);
    }
}

/// T30. The words and floats a state keeps for itself (+0x15C to +0x177 of
/// the player) [O3: every state reads and writes the same bytes and a
/// change of state leaves them].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StateScratch {
    pub words: [u32; 4],
    pub floats: [f32; 3],
}

impl StateScratch {
    /// The byte `index` bytes from +0x15C, 0 to 15 (the four words), in the original's byte order:
    /// big-endian, byte 0 is the high byte of `words[0]` (P1-02; 4d's families name their bytes
    /// through it).
    ///
    /// # Panics
    ///
    /// If `index` is beyond the four words.
    pub fn byte(&self, index: usize) -> u8 {
        let word = self.words[index / 4];
        word.to_be_bytes()[index % 4]
    }

    /// Stores the byte `index` (as [`StateScratch::byte`]).
    ///
    /// # Panics
    ///
    /// If `index` is beyond the four words.
    pub fn set_byte(&mut self, index: usize, value: u8) {
        let mut bytes = self.words[index / 4].to_be_bytes();
        bytes[index % 4] = value;
        self.words[index / 4] = u32::from_be_bytes(bytes);
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Vec<StateRow> {
        vec![
            StateRow {
                id: 0,
                class: StateClass(0),
                traits: StateTraits(0),
            },
            StateRow {
                id: 1,
                class: StateClass(-2),
                traits: StateTraits(0b1010),
            },
        ]
    }

    #[test]
    fn a_state_has_a_trait_when_any_bit_of_the_mask_is_set() {
        let table = table();
        let state = PlayerStateId(1);
        assert!(state_has(&table, state, StateTraits(0b0010)));
        assert!(state_has(&table, state, StateTraits(0b0110)));
        assert!(!state_has(&table, state, StateTraits(0b0101)));
        assert!(!state_has(&table, PlayerStateId(0), StateTraits(u32::MAX)));
    }

    #[test]
    fn the_class_is_the_rows_halfword_signed() {
        assert_eq!(state_class(&table(), PlayerStateId(1)), StateClass(-2));
    }

    #[test]
    #[should_panic(expected = "state 2 is beyond the state table of 2 rows")]
    fn a_state_beyond_the_table_panics() {
        state_class(&table(), PlayerStateId(2));
    }

    #[test]
    #[should_panic(expected = "state -1 is beyond the state table of 2 rows")]
    fn a_negative_state_panics() {
        state_has(&table(), PlayerStateId(-1), StateTraits(1));
    }

    #[test]
    fn the_block_reads_and_stores_its_words() {
        let mut machine = StateMachine {
            previous: PlayerStateId(1),
            current: PlayerStateId(2),
            next: PlayerStateId(3),
            interrupt: -5,
            reply: InterruptReply::IGNORED,
            unknown_10: 0,
        };
        assert_eq!(machine.current(), PlayerStateId(2));
        assert_eq!(
            machine.interrupt(),
            InterruptId(-5),
            "the halfword is sign-extended"
        );
        machine.set_reply(InterruptReply::ACCEPTED);
        assert_eq!(machine.reply, InterruptReply::ACCEPTED);
    }

    #[test]
    fn next_and_previous_read_their_ids() {
        let machine = StateMachine {
            previous: PlayerStateId(1),
            next: PlayerStateId(3),
            ..StateMachine::default()
        };
        assert_eq!(machine.next(), PlayerStateId(3));
        assert_eq!(machine.previous(), PlayerStateId(1));
        let table = table();
        assert!(machine.previous_is(&table, StateClass(-2)));
        assert!(!machine.previous_is(&table, StateClass(0)));
        let machine = StateMachine {
            next: PlayerStateId(1),
            ..StateMachine::default()
        };
        assert!(machine.next_is(&table, StateClass(-2)));
        assert!(!machine.next_is(&table, StateClass(0)));
    }

    #[test]
    fn reset_clears_the_three_ids_and_nothing_else() {
        let mut machine = StateMachine {
            previous: PlayerStateId(1),
            current: PlayerStateId(2),
            next: PlayerStateId(3),
            interrupt: 5,
            reply: InterruptReply::ACCEPTED,
            unknown_10: 9,
        };
        machine.reset();
        assert_eq!(
            machine,
            StateMachine {
                interrupt: 5,
                reply: InterruptReply::ACCEPTED,
                unknown_10: 9,
                ..StateMachine::default()
            }
        );
    }

    #[test]
    fn the_scratch_bytes_are_big_endian() {
        let mut scratch = StateScratch {
            words: [0x0102_0304, 0, 0, 0xAABB_CCDD],
            floats: [0.0; 3],
        };
        assert_eq!(scratch.byte(0), 0x01);
        assert_eq!(scratch.byte(3), 0x04);
        assert_eq!(scratch.byte(12), 0xAA);
        scratch.set_byte(5, 0x7F);
        assert_eq!(scratch.words, [0x0102_0304, 0x007F_0000, 0, 0xAABB_CCDD]);
        scratch.set_byte(15, 0);
        assert_eq!(scratch.words[3], 0xAABB_CC00);
    }

    #[test]
    #[should_panic]
    fn a_scratch_byte_beyond_the_words_panics() {
        StateScratch::default().byte(16);
    }

    // The hooks of the world below log into the roster's `previous_main` (a digit each).
    mod hooks {
        use super::*;
        use crate::actors::player::Player;
        use crate::actors::player::test_world::TestWorld;

        fn log(world: &mut TestWorld, digit: i16) {
            let players = world.players_mut();
            players.previous_main = players.previous_main * 10 + digit;
        }

        fn exit_ten(world: &mut TestWorld, player: PlayerSlot) {
            if world.players().previous_main == 0 {
                log(world, 1);
                set_state(world, player, PlayerStateId(30));
            } else {
                log(world, 4);
            }
        }

        fn enter_thirty(world: &mut TestWorld, _: PlayerSlot) {
            log(world, 3);
        }

        fn update_ten(world: &mut TestWorld, _: PlayerSlot) {
            log(world, 7);
        }

        fn interrupt_ten(world: &mut TestWorld, player: PlayerSlot) {
            let machine = &mut world.player_mut(player).state;
            machine.reply = InterruptReply(machine.interrupt);
        }

        impl StateTableWorld for TestWorld {
            fn state_hook(
                &mut self,
                state: PlayerStateId,
                script: StateScript,
            ) -> Option<StateHook<Self>> {
                match (state.0, script) {
                    (10, StateScript::Exit) => Some(exit_ten),
                    (30, StateScript::Enter) => Some(enter_thirty),
                    (10, StateScript::Interrupt) => Some(interrupt_ten),
                    (10, StateScript::Update) => Some(update_ten),
                    _ => None,
                }
            }
        }

        fn world_in(current: i32) -> TestWorld {
            let mut world = TestWorld::default();
            let mut player = Player::new(PlayerSlot(0));
            player.state.current = PlayerStateId(current);
            world.players.slots[0] = Some(Box::new(player));
            world
        }

        #[test]
        fn state_zero_changes_nothing() {
            let mut world = world_in(10);
            set_state(&mut world, PlayerSlot(0), PlayerStateId::NONE);
            assert_eq!(world.player(PlayerSlot(0)).state.current, PlayerStateId(10));
            assert_eq!(world.players().previous_main, 0);
        }

        #[test]
        fn a_change_moves_the_states_and_runs_the_enter_hook() {
            let mut world = world_in(20);
            set_state(&mut world, PlayerSlot(0), PlayerStateId(30));
            let machine = world.player(PlayerSlot(0)).state;
            assert_eq!(machine.previous, PlayerStateId(20));
            assert_eq!(machine.current, PlayerStateId(30));
            assert_eq!(machine.next, PlayerStateId::NONE);
            assert_eq!(world.players().previous_main, 3);
        }

        #[test]
        fn the_stores_after_the_exit_hook_read_the_block_again() {
            // The exit hook of 10 changes the state to 30 itself; the outer call then goes on
            // with what the block holds: previous is 30 and current is the cleared next.
            let mut world = world_in(10);
            set_state(&mut world, PlayerSlot(0), PlayerStateId(20));
            let machine = world.player(PlayerSlot(0)).state;
            assert_eq!(machine.previous, PlayerStateId(30));
            assert_eq!(machine.current, PlayerStateId::NONE);
            assert_eq!(machine.next, PlayerStateId::NONE);
            assert_eq!(world.players().previous_main, 143);
        }

        #[test]
        fn the_update_runs_the_current_states_hook_once() {
            let mut world = world_in(10);
            update_state(&mut world, PlayerSlot(0));
            assert_eq!(world.players().previous_main, 7);
            let mut world = world_in(11);
            update_state(&mut world, PlayerSlot(0));
            assert_eq!(world.players().previous_main, 0, "no hook, no call");
        }

        #[test]
        fn an_interrupt_stores_its_low_halfword_and_returns_the_reply_after_the_hook() {
            let mut world = world_in(10);
            let reply = send_interrupt(&mut world, PlayerSlot(0), InterruptId(0x12345));
            let machine = world.player(PlayerSlot(0)).state;
            assert_eq!(machine.interrupt, 0x2345);
            assert_eq!(reply, InterruptReply(0x2345));
            let mut world = world_in(11);
            let reply = send_interrupt(&mut world, PlayerSlot(0), InterruptId(8));
            assert_eq!(reply, InterruptReply::IGNORED);
        }
    }
}
