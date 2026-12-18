//! `actors::transformations::mumbo::states::idle` (TU `bs/mum/still.c`, overlay `bsmumstill`):
//! Mumbo's idle (0xE5) with its two fidgets and the decision every standing state shares, and the
//! landing (0xEF).
//!
//! The idle's phase is the scratch word +0x15C ([`MumboIdlePhase`], G7, O2) and its fidget cursor
//! the word +0x160. The fidget cycle's order is ROM content ([`IdleFidgets`]: symbol
//! `D_80800400_bsmumstill`, four bytes), reached through the narrow trait [`MumboTablesWorld`]
//! (the plan's `StateTablesWorld` of group S1 is not on main); no value of it is written here.

use super::common::{MumboBounds, enter_mumbo_session, leave_mumbo_session, mumbo_interrupt, row};
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::detonator::states::DetonatorStates;
use bt_input::mapping::ControllerButton;

/// Mumbo's idle phases (the scratch word +0x15C).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MumboIdlePhase(pub u32);

impl MumboIdlePhase {
    /// The state's end: the blink stops and the eyes open.
    pub const END: Self = Self(0);
    /// Standing: the idle's animation plays once.
    pub const STANDING: Self = Self(1);
    /// A fidget: the second animation plays once, with its sounds.
    pub const FIDGET: Self = Self(2);
}

/// The ROM tables of the idle: the order of the fidget phases (`D_80800400_bsmumstill`, four
/// bytes). The loader of `bt_game` fills it from the ROM.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IdleFidgets {
    /// The phase of each step of the fidget cycle.
    pub modes: [u8; 4],
}

/// Where the world keeps the family's ROM tables.
pub trait MumboTablesWorld {
    /// The idle's fidget table.
    fn idle_fidgets(&self) -> &IdleFidgets;
}

/// The idle's animations: the standing and the fidget, with their durations.
const STAND_ANIMATION: (i32, f32) = (0xB5, 6.03);
const FIDGET_ANIMATION: (i32, f32) = (0xB6, 2.05);
/// The fidget's three sounds: where in the animation, sound, pitch and volume.
const FIDGET_SOUNDS: [(f32, i32, f32, i32); 3] = [
    (0.1257, 0x3FF, 1.0, 32000),
    (0.3957, 0x3FF, 1.1, 28000),
    (0.572, 0x4BA, 1.2, 25000),
];
/// The cursor wraps to 0 from this on.
const FIDGET_WRAP: u32 = 2;
/// The buttons the idle's decision reads.
const JUMP_BUTTON: ControllerButton = ControllerButton::A;
const ATTACK_BUTTON: ControllerButton = ControllerButton::B;

/// The state the standing states go on to (`func_80800000_bsmumstill`): every later test overrides
/// the earlier ones (the original's order, no early return): the stick's zone is the walk or the
/// run, A the jump, the first person's request and the slide the drone's, B the wand attack, a
/// hard fall the fall, the water the swim's idle.
#[doc(alias = "func_80800000_bsmumstill")]
pub fn idle_next_state<W: PlayersState + DetonatorStates>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    let mut next = next;
    match world.player(player).stick.zone() {
        StickZone::First => next = PlayerStateId::MUMBO_WALK,
        StickZone::Second => next = PlayerStateId::MUMBO_RUN,
        _ => {}
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::MUMBO_JUMP;
    }
    if world.first_person_requested(player) {
        next = world.request_drone(player, DroneRequest::Look);
    }
    if world.player(player).slip_requested() {
        next = world.request_drone(player, DroneRequest::Slide);
    }
    if world.button_pressed(player, ATTACK_BUTTON) {
        next = PlayerStateId::MUMBO_WAND_ATTACK;
    }
    if world.player(player).is_falling_far() {
        next = PlayerStateId::MUMBO_FALL;
    }
    if world.player(player).in_water() != 0 {
        next = PlayerStateId::MUMBO_SWIM_IDLE;
    }
    next
}

/// The next fidget's phase from the ROM table (`func_808000EC_bsmumstill`): the cursor (+0x160)
/// wraps to 0 from 2 on and steps after it reads.
#[doc(alias = "func_808000EC_bsmumstill")]
pub fn next_fidget<W: MumboBounds>(world: &mut W, player: PlayerSlot) -> MumboIdlePhase {
    if world.player(player).scratch.words[1] >= FIDGET_WRAP {
        world.player_mut(player).scratch.words[1] = 0;
    }
    let cursor = world.player(player).scratch.words[1];
    let mode = world.idle_fidgets().modes[cursor as usize];
    world.player_mut(player).scratch.words[1] = cursor + 1;
    MumboIdlePhase(u32::from(mode))
}

/// Switches the idle to a phase (`func_8080011C_bsmumstill`): from phase 0 the cursor, the modes,
/// the speed and the blink are set; the phase is stored; 1 and 2 play their animation once, 0
/// stops the blink and opens the eyes.
#[doc(alias = "func_8080011C_bsmumstill")]
pub fn set_idle_phase<W: MumboBounds>(world: &mut W, player: PlayerSlot, phase: MumboIdlePhase) {
    if world.player(player).scratch.words[0] == MumboIdlePhase::END.0 {
        world.player_mut(player).scratch.words[1] = 0;
        world.set_modes(
            player,
            PlayerAnimUpdateMode(1),
            YawUpdateMode(1),
            TurnMode(1),
            PlayerPhysicsMode(2),
        );
        world.player_mut(player).physics.set_target_speed(0.0);
        world.start_idle_blink(player);
    }
    world.player_mut(player).scratch.words[0] = phase.0;
    match phase {
        MumboIdlePhase::STANDING => {
            let settings = *world.animation_settings();
            world.player_mut(player).animation.play_once_smooth(
                &settings,
                STAND_ANIMATION.0,
                STAND_ANIMATION.1,
            );
        }
        MumboIdlePhase::FIDGET => {
            let settings = *world.animation_settings();
            world.player_mut(player).animation.play_once_smooth(
                &settings,
                FIDGET_ANIMATION.0,
                FIDGET_ANIMATION.1,
            );
        }
        MumboIdlePhase::END => {
            world.stop_blink(player);
            world.open_eyes(player);
        }
        _ => {}
    }
}

// ---------------------------------------------------------- land (0xEF)

/// The landing's exit (`func_808001F0_bsmumstill`).
#[doc(alias = "func_808001F0_bsmumstill")]
pub fn land_exit<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    leave_mumbo_session(world, player);
}

/// The landing's enter (`func_80800210_bsmumstill`): the session, the modes.
#[doc(alias = "func_80800210_bsmumstill")]
pub fn land_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
}

/// The landing's update (`func_8080024C_bsmumstill`): the idle when the animation has stopped,
/// then the standing states' decision.
#[doc(alias = "func_8080024C_bsmumstill")]
pub fn land_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_stopped() {
        next = PlayerStateId::MUMBO_IDLE;
    }
    let next = idle_next_state(world, player, next);
    world.set_state(player, next);
}

/// The landing's row of the state table (`bsmumstill_entrypoint_0`).
#[doc(alias = "bsmumstill_entrypoint_0")]
#[doc(alias = "_bsmumstill_entrypoint_0")]
pub fn land_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, land_exit, land_enter, land_update, mumbo_interrupt)
}

// ---------------------------------------------------------- idle (0xE5)

/// The idle's exit (`func_808002A4_bsmumstill`): the session's end, the phase 0.
#[doc(alias = "func_808002A4_bsmumstill")]
pub fn idle_exit<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    leave_mumbo_session(world, player);
    set_idle_phase(world, player, MumboIdlePhase::END);
}

/// The idle's enter (`func_808002D0_bsmumstill`): the session, the phase 0 stored, then the
/// standing.
#[doc(alias = "func_808002D0_bsmumstill")]
pub fn idle_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    world.player_mut(player).scratch.words[0] = MumboIdlePhase::END.0;
    set_idle_phase(world, player, MumboIdlePhase::STANDING);
}

/// The idle's update (`func_80800300_bsmumstill`): the fidget's three sounds, the next fidget when
/// the animation has stopped, then the standing states' decision.
#[doc(alias = "func_80800300_bsmumstill")]
pub fn idle_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).scratch.words[0] == MumboIdlePhase::FIDGET.0 {
        for (at, sound, pitch, volume) in FIDGET_SOUNDS {
            if world.player(player).animation.is_at(at) {
                world.play_voice_with_volume(player, sound, pitch, volume);
            }
        }
    }
    if world.player(player).animation.is_stopped() {
        let phase = next_fidget(world, player);
        set_idle_phase(world, player, phase);
    }
    let next = idle_next_state(world, player, PlayerStateId::NONE);
    world.set_state(player, next);
}

/// The idle's row of the state table (`bsmumstill_entrypoint_1`).
#[doc(alias = "bsmumstill_entrypoint_1")]
#[doc(alias = "_bsmumstill_entrypoint_1")]
pub fn idle_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, idle_exit, idle_enter, idle_update, mumbo_interrupt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::{Player, Players};
    use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};

    /// The world of the decision: which buttons are down, whether the first person is asked for,
    /// and the state the drone hands out.
    #[derive(Default)]
    struct DecisionWorld {
        players: Players<DecisionWorld>,
        a_down: bool,
        b_down: bool,
        first_person: bool,
        drone_state: PlayerStateId,
    }

    impl PoseBuffers for DecisionWorld {
        type Buffer = ();
        fn allocate_pose(&mut self) -> PoseHandle {
            unreachable!()
        }
        fn release_pose(&mut self, _: PoseHandle) {
            unreachable!()
        }
        fn pose_buffer(&mut self, _: PoseHandle) -> Self::Buffer {
            unreachable!()
        }
        fn reset_pose_to_identity(&mut self, _: Self::Buffer) {
            unreachable!()
        }
        fn blend_poses(&mut self, _: Self::Buffer, _: Self::Buffer, _: Self::Buffer, _: f32) {
            unreachable!()
        }
    }

    impl AnimationEvaluator for DecisionWorld {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    impl PlayersState for DecisionWorld {
        fn players(&self) -> &Players<Self> {
            &self.players
        }
        fn players_mut(&mut self) -> &mut Players<Self> {
            &mut self.players
        }
    }

    impl crate::actors::player::states::answers::StateAnswers for DecisionWorld {
        fn answer_interrupt(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn answer_interrupt_later(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn answer_interrupt_carrying(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn drone_state(
            &mut self,
            _: PlayerSlot,
            _: crate::actors::player::state_machine::DroneRequest<'_>,
        ) -> PlayerStateId {
            unreachable!()
        }
        fn state_from_flags(&mut self, _: PlayerSlot, _: PlayerStateId) -> PlayerStateId {
            unreachable!()
        }
        fn attack_state(&mut self, _: PlayerSlot, _: PlayerStateId, _: bool) -> PlayerStateId {
            unreachable!()
        }
    }

    impl DetonatorStates for DecisionWorld {
        fn button_pressed(&mut self, _: PlayerSlot, button: ControllerButton) -> bool {
            match button {
                ControllerButton::A => self.a_down,
                ControllerButton::B => self.b_down,
                _ => unreachable!(),
            }
        }
        fn button_released(&mut self, _: PlayerSlot, _: ControllerButton) -> bool {
            unreachable!()
        }
        fn set_state(&mut self, _: PlayerSlot, _: PlayerStateId) {
            unreachable!()
        }
        fn set_modes(
            &mut self,
            _: PlayerSlot,
            _: PlayerAnimUpdateMode,
            _: YawUpdateMode,
            _: TurnMode,
            _: PlayerPhysicsMode,
        ) {
            unreachable!()
        }
        fn align_to_floor(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn about_to_land(&mut self, _: PlayerSlot, _: i32) -> bool {
            unreachable!()
        }
        fn first_person_requested(&mut self, _: PlayerSlot) -> bool {
            self.first_person
        }
        fn request_drone(&mut self, _: PlayerSlot, _: DroneRequest<'_>) -> PlayerStateId {
            self.drone_state
        }
        fn drone_enter(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn drone_update(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn drone_exit(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn drone_interrupt(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn start_death_in_place(&mut self, _: PlayerSlot, _: f32) {
            unreachable!()
        }
        fn update_death_in_place(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn leave_death_in_place(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn answer_death_interrupt(&mut self, _: PlayerSlot) {
            unreachable!()
        }
    }

    fn world() -> DecisionWorld {
        let mut world = DecisionWorld {
            drone_state: PlayerStateId::MUMBO_DRONE,
            ..DecisionWorld::default()
        };
        world.players.slots[0] = Some(Box::new(Player::new(PlayerSlot(0))));
        world
    }

    fn decide(world: &mut DecisionWorld) -> PlayerStateId {
        idle_next_state(world, PlayerSlot(0), PlayerStateId::MUMBO_IDLE)
    }

    #[test]
    fn nothing_pressed_keeps_the_state() {
        assert_eq!(decide(&mut world()), PlayerStateId::MUMBO_IDLE);
    }

    #[test]
    fn a_alone_jumps() {
        let mut world = world();
        world.a_down = true;
        assert_eq!(decide(&mut world), PlayerStateId::MUMBO_JUMP);
    }

    #[test]
    fn b_beats_a_and_the_first_person_beats_a() {
        let mut world = world();
        world.a_down = true;
        world.b_down = true;
        assert_eq!(decide(&mut world), PlayerStateId::MUMBO_WAND_ATTACK);
        world.b_down = false;
        world.first_person = true;
        assert_eq!(decide(&mut world), PlayerStateId::MUMBO_DRONE);
    }

    #[test]
    fn b_alone_attacks() {
        let mut world = world();
        world.b_down = true;
        assert_eq!(decide(&mut world), PlayerStateId::MUMBO_WAND_ATTACK);
    }
}
