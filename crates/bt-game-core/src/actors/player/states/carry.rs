//! `actors::player::states::carry` (TU `bs/carry.c`, overlay `bscarry`): Banjo-Kazooie carrying a held
//! object: the idle (0x3A), the run (0x3B), the walk (0x9F), the drone (0x40) and the rest (0xA0) states,
//! with the session that pushes and pops the stick's zones ([`enter_carry_session`],
//! [`leave_carry_session`]) and the services the carry states and the throw ([`throw`](super::throw)) ask
//! of other owners' code ([`CarryServices`]).
//!
//! Equivalence decisions:
//! - The session is skipped while the neighbouring state has the trait [`StateTraits::CARRYING`]
//!   (`func_8009E6C4`/`func_8009E69C` are [`StateMachine::previous_has`] and [`StateMachine::next_has`]).
//! - The original's calls without arguments (`func_80800208_bscarry()`, `func_808001D4_bscarry()`,
//!   `_bsdrone_entrypoint_2()`, `_bsdrone_entrypoint_3()`, `_bsrest_entrypoint_14()`,
//!   `_bsrest_entrypoint_16`'s caller and `bastick_getZone()`) pass the player still in `$a0`, and the
//!   K&R definitions declared with a result and no `return` hand the callee's value through; the port
//!   passes the player and returns nothing the callers read.
//! - The floats the C passes as bit patterns through `int` parameters (`0x3ECCCCCD`, `0x3F666666`,
//!   `0x3F800000`, `0x447A0000`, `0x41400000`) are the floats 0.4, 0.9, 1.0, 1000.0 and 12.0; the
//!   frames are floats in the original's parameter. The extra argument of `_bahold_entrypoint_5` is
//!   dropped ([`Carry::held`](crate::actors::player::abilities::carry::Carry::held)).
//! - The run update's `next_state` is a `u8` local in the C (the values are below 256: no effect).
//! - The exits of the walk, the idle and the run (`func_8080027C_bscarry`, `func_808003D8_bscarry`,
//!   `func_80800500_bscarry`) are three copies of the session's leave: one function, [`carry_exit`], that
//!   the three getters name.
//! - The five state tables (`D_808007B0_bscarry` to `D_808007F0_bscarry`) are the getters
//!   [`carry_walk_hook`], [`carry_idle_hook`], [`carry_run_hook`], [`carry_drone_hook`] and
//!   [`carry_rest_hook`]; the walk's, the idle's, the run's and the rest's interrupt entry is
//!   [`carry_interrupt`], the drone's [`carry_drone_interrupt`].
//!
//! [`StateMachine::previous_has`]: crate::actors::player::state_machine::StateMachine::previous_has
//! [`StateMachine::next_has`]: crate::actors::player::state_machine::StateMachine::next_has

use super::beak_barge::AttackServices;
use super::kazooie::hook_of;
use crate::actors::framework::markers::MarkerId;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, PlayerStateTimerId, PlayersState, StateHook, StateScript, StateTraits, TurnMode,
    YawUpdateMode,
};
use bt_core::math::scalar::lerp;
use bt_core::math::vec3::Vec3;

/// What the carry states and the throw ask of other owners' code besides what the six attack states ask
/// ([`AttackServices`]): one method per original callee (the verification adapter answers each by a stub
/// at the callee's address). A narrow trait of this group (note 12); the player's own blocks are used
/// directly.
pub trait CarryServices {
    /// `_bsdrone_entrypoint_0`. The drone state's enter hook.
    fn drone_enter(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_1`. The drone state's update hook.
    fn drone_update(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_2`. The drone state's exit hook.
    fn drone_exit(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_3`. The drone state's interrupt hook.
    fn drone_interrupt(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_16`. The rest state's enter.
    fn enter_rest(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_14`. The rest state's end.
    fn leave_rest(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_20`. The rest state's update; true once the control lock is out.
    fn update_rest(&mut self, player: PlayerSlot) -> bool;
    /// `func_800A2CE8`. A step of a kind when the animation has passed the frame.
    fn step_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8);
    /// `func_8008E9AC`. The item the player carries.
    fn carried_item(&mut self, player: PlayerSlot) -> i32;
    /// `func_8008F6B8`. Takes the carried actor in the hands again when it is the item, else queues the
    /// spawn of one.
    fn hold_item(&mut self, player: PlayerSlot, item: i32);
    /// `bahold_entrypoint_6`. Takes the actor of a marker in the player's hands.
    fn hold_marker(&mut self, player: PlayerSlot, marker: MarkerId);
    /// `func_800A33CC`. Where a throw aims.
    fn throw_target(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_80106790` and the write of the actor's lifecycle bit 22: marks the held actor as thrown.
    fn mark_thrown(&mut self, marker: MarkerId);
}

/// The bound of the carry states' functions.
pub trait CarryBounds: PlayersState + AttackServices + CarryServices {}

impl<W> CarryBounds for W where W: PlayersState + AttackServices + CarryServices {}

/// The interrupt that drops the carried item (code 0x12).
pub(super) const DROP_CARRIED: InterruptId = InterruptId(0x12);
/// The interrupt that asks for a throw (code 0x16).
const THROW_REQUEST: InterruptId = InterruptId(0x16);
/// The state timer a throw request waits on (timer 1).
const THROW_TIMER: PlayerStateTimerId = PlayerStateTimerId(1);

/// The carry idle (0x3A), run (0x3B) and walk (0x9F), the stand (1) and the rest's fallback (0x73).
pub const CARRY_IDLE: PlayerStateId = PlayerStateId(0x3A);
pub const CARRY_RUN: PlayerStateId = PlayerStateId(0x3B);
pub const CARRY_WALK: PlayerStateId = PlayerStateId(0x9F);
pub const THROW_STATE: PlayerStateId = PlayerStateId(0x5B);
const STAND_STATE: PlayerStateId = PlayerStateId(1);
const DROP_STATE: PlayerStateId = PlayerStateId(0x73);

/// The interrupt hook of the walk, the idle, the run and the rest (`func_80800000_bscarry`): a talk is
/// taken, a drop lets go of the item, a throw request goes to the throw once its timer is done.
#[doc(alias = "func_80800000_bscarry")]
pub fn carry_interrupt<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    let interrupt = world.player(player).state.interrupt();
    match interrupt {
        InterruptId::TALK => {
            world
                .player_mut(player)
                .state
                .set_reply(InterruptReply::ACCEPTED);
            world.set_state(player, PlayerStateId::TALK);
        }
        DROP_CARRIED => {
            let item = world.carried_item(player);
            world.hold_item(player, item);
        }
        THROW_REQUEST => {
            if world.player(player).state_timers.is_done(THROW_TIMER) {
                world.set_state(player, THROW_STATE);
                world
                    .player_mut(player)
                    .state
                    .set_reply(InterruptReply::ACCEPTED);
            } else {
                world
                    .player_mut(player)
                    .state
                    .set_reply(InterruptReply::IGNORED);
            }
        }
        _ => world.answer_interrupt(player),
    }
}

/// The drone's interrupt hook (`func_808000D0_bscarry`): the talk, the drop and the throw request go to
/// [`carry_interrupt`], the rest to the drone's.
#[doc(alias = "func_808000D0_bscarry")]
pub fn carry_drone_interrupt<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    match world.player(player).state.interrupt() {
        InterruptId::TALK | DROP_CARRIED | THROW_REQUEST => carry_interrupt(world, player),
        _ => world.drone_interrupt(player),
    }
}

/// The walk speed from the stick's zone (`func_80800128_bscarry`): 0 in the dead zone, 30 to 60 in the
/// first and 60 to 300 in the second; the other zones leave it.
#[doc(alias = "func_80800128_bscarry")]
pub fn apply_carry_speed<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    let position = this.stick.zone_position();
    match this.stick.zone() {
        StickZone::Dead => this.physics.set_target_speed(0.0),
        StickZone::First => this.physics.set_target_speed(lerp(position, 30.0, 60.0)),
        StickZone::Second => this.physics.set_target_speed(lerp(position, 60.0, 300.0)),
        _ => {}
    }
}

/// Pops the carry's stick zones unless the state after carries too (`func_808001D4_bscarry`).
#[doc(alias = "func_808001D4_bscarry")]
pub fn leave_carry_session<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    let next_carries = world
        .player(player)
        .state
        .next_has(&world.players().state_table, StateTraits::CARRYING);
    if !next_carries {
        world.player_mut(player).stick.pop_zones();
    }
}

/// Pushes the stick's zones and sets the carry's unless the state before carried too
/// (`func_80800208_bscarry`): the zones end at 0.03, 0.2 and 1.0.
#[doc(alias = "func_80800208_bscarry")]
pub fn enter_carry_session<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    let previous_carries = world
        .player(player)
        .state
        .previous_has(&world.players().state_table, StateTraits::CARRYING);
    if !previous_carries {
        let stick = &mut world.player_mut(player).stick;
        stick.push_zones();
        stick.set_zone_max(0, 0.03);
        stick.set_zone_max(1, 0.2);
        stick.set_zone_max(2, 1.0);
    }
}

/// The exit of the walk, the idle and the run (`func_8080027C_bscarry`, `func_808003D8_bscarry`,
/// `func_80800500_bscarry`): the session's leave.
#[doc(alias = "func_8080027C_bscarry")]
#[doc(alias = "func_808003D8_bscarry")]
#[doc(alias = "func_80800500_bscarry")]
pub fn carry_exit<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    leave_carry_session(world, player);
}

/// The walk's enter hook (`func_8080029C_bscarry`).
#[doc(alias = "func_8080029C_bscarry")]
pub fn carry_walk_enter<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    enter_carry_session(world, player);
    let settings = world.animation_settings();
    let this = world.player_mut(player);
    this.animation.play_loop_smooth(&settings, 0x28, 0.8);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world
        .player_mut(player)
        .animation
        .set_speed_range(30.0, 60.0, 1.8, 1.2);
}

/// The walk's update hook (`func_80800310_bscarry`).
#[doc(alias = "func_80800310_bscarry")]
pub fn carry_walk_update<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.step_at_frame(player, 0.4, 4);
    world.step_at_frame(player, 0.9, 3);
    apply_carry_speed(world, player);
    let this = world.player(player);
    match this.stick.zone() {
        StickZone::Dead => {
            if this.physics.slower_than(1.0) {
                next = CARRY_IDLE;
            }
        }
        StickZone::Second => next = CARRY_RUN,
        _ => {}
    }
    if this.carry.held().is_none() {
        next = STAND_STATE;
    }
    world.set_state(player, next);
}

/// The walk's state table (`D_808007B0_bscarry`, `bscarry_entrypoint_0`).
#[doc(alias = "bscarry_entrypoint_0")]
#[must_use]
pub fn carry_walk_hook<W: CarryBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        carry_exit::<W>,
        carry_walk_enter::<W>,
        carry_walk_update::<W>,
        carry_interrupt::<W>,
    )
}

/// The idle's enter hook (`func_808003F8_bscarry`).
#[doc(alias = "func_808003F8_bscarry")]
pub fn carry_idle_enter<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    enter_carry_session(world, player);
    let settings = world.animation_settings();
    let this = world.player_mut(player);
    this.animation.play_loop_smooth(&settings, 0x72, 1.2);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    let this = world.player_mut(player);
    this.physics.set_target_speed(0.0);
    this.pitch.set_rate(1000.0, 12.0);
    this.roll.set_rate(1000.0, 12.0);
}

/// The idle's update hook (`func_8080047C_bscarry`).
#[doc(alias = "func_8080047C_bscarry")]
pub fn carry_idle_update<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let this = world.player(player);
    match this.stick.zone() {
        StickZone::First => next = CARRY_WALK,
        StickZone::Second => next = CARRY_RUN,
        _ => {}
    }
    if this.carry.held().is_none() {
        next = STAND_STATE;
    }
    world.set_state(player, next);
}

/// The idle's state table (`D_808007C0_bscarry`, `bscarry_entrypoint_1`).
#[doc(alias = "bscarry_entrypoint_1")]
#[must_use]
pub fn carry_idle_hook<W: CarryBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        carry_exit::<W>,
        carry_idle_enter::<W>,
        carry_idle_update::<W>,
        carry_interrupt::<W>,
    )
}

/// The run's enter hook (`func_80800520_bscarry`).
#[doc(alias = "func_80800520_bscarry")]
pub fn carry_run_enter<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    enter_carry_session(world, player);
    let settings = world.animation_settings();
    let this = world.player_mut(player);
    this.animation.play_loop_smooth(&settings, 0x73, 0.8);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world
        .player_mut(player)
        .animation
        .set_speed_range(60.0, 300.0, 0.84, 0.4);
}

/// The run's update hook (`func_80800594_bscarry`).
#[doc(alias = "func_80800594_bscarry")]
pub fn carry_run_update<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.step_at_frame(player, 0.4, 4);
    world.step_at_frame(player, 0.9, 3);
    apply_carry_speed(world, player);
    let this = world.player(player);
    match this.stick.zone() {
        StickZone::Dead => {
            if this.physics.slower_than(1.0) {
                next = CARRY_IDLE;
            }
        }
        StickZone::First => next = CARRY_WALK,
        _ => {}
    }
    if this.carry.held().is_none() {
        next = STAND_STATE;
    }
    world.set_state(player, next);
}

/// The run's state table (`D_808007D0_bscarry`, `bscarry_entrypoint_2`).
#[doc(alias = "bscarry_entrypoint_2")]
#[must_use]
pub fn carry_run_hook<W: CarryBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        carry_exit::<W>,
        carry_run_enter::<W>,
        carry_run_update::<W>,
        carry_interrupt::<W>,
    )
}

/// The drone's exit hook (`func_8080065C_bscarry`): the drone's exit, then the session's leave.
#[doc(alias = "func_8080065C_bscarry")]
pub fn carry_drone_exit<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_exit(player);
    leave_carry_session(world, player);
}

/// The drone's enter hook (`func_80800684_bscarry`): the session's enter, then the drone's.
#[doc(alias = "func_80800684_bscarry")]
pub fn carry_drone_enter<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    enter_carry_session(world, player);
    world.drone_enter(player);
}

/// The drone's update hook (`func_808006AC_bscarry`).
#[doc(alias = "func_808006AC_bscarry")]
pub fn carry_drone_update<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_update(player);
}

/// The drone's state table (`D_808007E0_bscarry`, `bscarry_entrypoint_3`).
#[doc(alias = "bscarry_entrypoint_3")]
#[must_use]
pub fn carry_drone_hook<W: CarryBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        carry_drone_exit::<W>,
        carry_drone_enter::<W>,
        carry_drone_update::<W>,
        carry_drone_interrupt::<W>,
    )
}

/// The rest's exit hook (`func_808006E0_bscarry`): the rest's end, then the session's leave.
#[doc(alias = "func_808006E0_bscarry")]
pub fn carry_rest_exit<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_rest(player);
    leave_carry_session(world, player);
}

/// The rest's enter hook (`func_80800708_bscarry`): the session's enter, then the rest's.
#[doc(alias = "func_80800708_bscarry")]
pub fn carry_rest_enter<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    enter_carry_session(world, player);
    world.enter_rest(player);
}

/// The rest's update hook (`func_80800730_bscarry`): the idle once the rest's lock is out, the drop
/// when nothing is held.
#[doc(alias = "func_80800730_bscarry")]
pub fn carry_rest_update<W: CarryBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.update_rest(player) {
        next = CARRY_IDLE;
    }
    if world.player(player).carry.held().is_none() {
        next = DROP_STATE;
    }
    world.set_state(player, next);
}

/// The rest's state table (`D_808007F0_bscarry`, `bscarry_entrypoint_4`).
#[doc(alias = "bscarry_entrypoint_4")]
#[must_use]
pub fn carry_rest_hook<W: CarryBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        carry_rest_exit::<W>,
        carry_rest_enter::<W>,
        carry_rest_update::<W>,
        carry_interrupt::<W>,
    )
}

/// The test world's answers to the carry services: "no", 0 and a zero vector, each call logged.
#[cfg(test)]
pub(super) mod probe_services {
    use super::*;
    use crate::actors::player::states::beak_barge::probe::AttackProbe;

    impl CarryServices for AttackProbe {
        fn drone_enter(&mut self, _: PlayerSlot) {
            self.log.push("drone_enter".to_string());
        }
        fn drone_update(&mut self, _: PlayerSlot) {
            self.log.push("drone_update".to_string());
        }
        fn drone_exit(&mut self, _: PlayerSlot) {
            self.log.push("drone_exit".to_string());
        }
        fn drone_interrupt(&mut self, _: PlayerSlot) {
            self.log.push("drone_interrupt".to_string());
        }
        fn enter_rest(&mut self, _: PlayerSlot) {
            self.log.push("enter_rest".to_string());
        }
        fn leave_rest(&mut self, _: PlayerSlot) {
            self.log.push("leave_rest".to_string());
        }
        fn update_rest(&mut self, _: PlayerSlot) -> bool {
            self.log.push("update_rest".to_string());
            false
        }
        fn step_at_frame(&mut self, _: PlayerSlot, frame: f32, kind: i8) {
            self.log.push(format!("step_at_frame{:?}", (frame, kind)));
        }
        fn carried_item(&mut self, _: PlayerSlot) -> i32 {
            self.log.push("carried_item".to_string());
            0
        }
        fn hold_item(&mut self, _: PlayerSlot, item: i32) {
            self.log.push(format!("hold_item{:?}", (item,)));
        }
        fn hold_marker(&mut self, _: PlayerSlot, marker: MarkerId) {
            self.log.push(format!("hold_marker{:?}", (marker,)));
        }
        fn throw_target(&mut self, _: PlayerSlot) -> Vec3 {
            self.log.push("throw_target".to_string());
            Vec3::ZERO
        }
        fn mark_thrown(&mut self, marker: MarkerId) {
            self.log.push(format!("mark_thrown{:?}", (marker,)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::input::stick::StickZones;
    use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};

    fn in_zone(probe: &mut AttackProbe, zone: StickZone, position: f32) {
        probe.me().stick.zones = StickZones {
            position,
            zone,
            upper: [0.0; 5],
        };
    }

    #[test]
    fn the_carry_speed_follows_the_zone() {
        let mut probe = AttackProbe::new();
        probe.me().physics.set_target_speed(77.0);
        for (zone, position, speed) in [
            (StickZone::Dead, 0.5, 0.0),
            (StickZone::First, 0.0, 30.0),
            (StickZone::First, 1.0, 60.0),
            (StickZone::Second, 0.5, 180.0),
            (StickZone::Second, 1.0, 300.0),
        ] {
            in_zone(&mut probe, zone, position);
            apply_carry_speed(&mut probe, SLOT);
            assert_eq!(probe.me().physics.target_speed(), speed);
        }
        for zone in [StickZone::Third, StickZone::Fourth] {
            probe.me().physics.set_target_speed(77.0);
            in_zone(&mut probe, zone, 0.5);
            apply_carry_speed(&mut probe, SLOT);
            assert_eq!(probe.me().physics.target_speed(), 77.0);
        }
    }

    #[test]
    fn the_session_pushes_and_pops_the_zones_unless_the_neighbour_carries() {
        let mut probe = AttackProbe::new();
        probe.players.state_table = vec![
            crate::actors::player::StateRow {
                id: 0,
                class: crate::actors::player::StateClass(0),
                traits: StateTraits(0),
            },
            crate::actors::player::StateRow {
                id: 1,
                class: crate::actors::player::StateClass(0),
                traits: StateTraits::CARRYING,
            },
        ];
        // A neighbour that does not carry: the zones are pushed and set.
        probe.me().state.previous = PlayerStateId(0);
        enter_carry_session(&mut probe, SLOT);
        assert_eq!(probe.me().stick.saved_count, 1);
        assert_eq!(probe.me().stick.zones.upper[..3], [0.03, 0.2, 1.0]);
        // A neighbour that carries: nothing.
        probe.me().state.previous = PlayerStateId(1);
        enter_carry_session(&mut probe, SLOT);
        assert_eq!(probe.me().stick.saved_count, 1);
        probe.me().state.next = PlayerStateId(1);
        leave_carry_session(&mut probe, SLOT);
        assert_eq!(probe.me().stick.saved_count, 1);
        probe.me().state.next = PlayerStateId(0);
        leave_carry_session(&mut probe, SLOT);
        assert_eq!(probe.me().stick.saved_count, 0);
    }

    #[test]
    fn the_hooks_hand_out_the_four_functions_of_their_states() {
        type P = AttackProbe;
        let walk = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(carry_walk_hook::<P>(script), expected)
        };
        assert!(walk(StateScript::Exit, carry_exit::<P>));
        assert!(walk(StateScript::Enter, carry_walk_enter::<P>));
        assert!(walk(StateScript::Update, carry_walk_update::<P>));
        assert!(walk(StateScript::Interrupt, carry_interrupt::<P>));
        let idle = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(carry_idle_hook::<P>(script), expected)
        };
        assert!(idle(StateScript::Exit, carry_exit::<P>));
        assert!(idle(StateScript::Enter, carry_idle_enter::<P>));
        assert!(idle(StateScript::Update, carry_idle_update::<P>));
        assert!(idle(StateScript::Interrupt, carry_interrupt::<P>));
        let run = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(carry_run_hook::<P>(script), expected)
        };
        assert!(run(StateScript::Exit, carry_exit::<P>));
        assert!(run(StateScript::Enter, carry_run_enter::<P>));
        assert!(run(StateScript::Update, carry_run_update::<P>));
        assert!(run(StateScript::Interrupt, carry_interrupt::<P>));
        let drone = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(carry_drone_hook::<P>(script), expected)
        };
        assert!(drone(StateScript::Exit, carry_drone_exit::<P>));
        assert!(drone(StateScript::Enter, carry_drone_enter::<P>));
        assert!(drone(StateScript::Update, carry_drone_update::<P>));
        assert!(drone(StateScript::Interrupt, carry_drone_interrupt::<P>));
        let rest = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(carry_rest_hook::<P>(script), expected)
        };
        assert!(rest(StateScript::Exit, carry_rest_exit::<P>));
        assert!(rest(StateScript::Enter, carry_rest_enter::<P>));
        assert!(rest(StateScript::Update, carry_rest_update::<P>));
        assert!(rest(StateScript::Interrupt, carry_interrupt::<P>));
    }

    #[test]
    fn the_interrupt_codes_pick_their_answers() {
        let mut probe = AttackProbe::new();
        probe.me().state.interrupt = 8;
        carry_interrupt(&mut probe, SLOT);
        assert_eq!(probe.me().state.reply, InterruptReply::ACCEPTED);
        assert_eq!(
            probe.calls("set_state"),
            [format!("set_state{:?}", (PlayerStateId::TALK,))]
        );
        let mut probe = AttackProbe::new();
        probe.me().state.interrupt = 0x12;
        carry_interrupt(&mut probe, SLOT);
        assert_eq!(probe.log, ["carried_item", "hold_item(0,)"]);
        let mut probe = AttackProbe::new();
        probe.me().state.interrupt = 0x16;
        probe.me().state_timers.set(THROW_TIMER, 1.0);
        carry_interrupt(&mut probe, SLOT);
        assert_eq!(probe.me().state.reply, InterruptReply::IGNORED);
        assert!(probe.log.is_empty());
        probe.me().state_timers.set(THROW_TIMER, 0.0);
        carry_interrupt(&mut probe, SLOT);
        assert_eq!(probe.me().state.reply, InterruptReply::ACCEPTED);
        assert_eq!(
            probe.calls("set_state"),
            [format!("set_state{:?}", (THROW_STATE,))]
        );
        let mut probe = AttackProbe::new();
        probe.me().state.interrupt = 0x33;
        carry_interrupt(&mut probe, SLOT);
        assert_eq!(probe.log, ["answer_interrupt"]);
    }

    #[test]
    fn the_drone_forwards_only_its_three_codes_to_the_carry() {
        for (code, forwarded) in [(8, true), (0x12, true), (0x16, true), (0x33, false)] {
            let mut probe = AttackProbe::new();
            probe.me().state.interrupt = code;
            carry_drone_interrupt(&mut probe, SLOT);
            assert_eq!(probe.calls("drone_interrupt").is_empty(), forwarded);
            assert!(probe.calls("answer_interrupt").is_empty());
        }
    }
}
