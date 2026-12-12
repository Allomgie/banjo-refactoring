//! The drone state's request (`Drone`, `ba/drone`, `overlays/ba/drone.c`) and its functions.
//!
//! The block at +0x54 of a player holds what the game asks of a player it drives: the mode that
//! runs, the mode that waits, and what a walk needs. This step (4c K0-a) ports the accessors and
//! setters of the block: [`Drone::mode_property`] (`badrone_entrypoint_1`), [`Drone::mode`]
//! (`_3`), [`Drone::reset_walk`] (`_5`), [`Drone::set_pass_through`] (`_10`),
//! [`Drone::set_on_arrival`] (`_11`) and [`Drone::set_look_point`] (`_33`). Step K1b adds the
//! requests other than a walk: [`request_drone`] (`func_80800348_badrone` and
//! `badrone_entrypoint_17` to `_29`). The rest of the TU (4c rest): the readers and setters
//! (`_2`, `_4`, `_7`, `_8`, `_9`, `_12`, `_31`, `_32`), [`call_on_arrival`] (`_6`),
//! [`Player::retarget_walk`] (`_13`), [`walk_to`] (`_14` to `_16`), [`Player::looks_on_land`]
//! (`_30`) and the drone memory's [`Player::hold_drone_memory`] and
//! [`Player::release_drone_memory`] (`overlays/ba/dronemem.c`).
//!
//! Equivalence decisions:
//!
//! * A mode beyond the sixteen rows of the mode table panics (Q-4c3-6): the original reads beside
//!   the table.
//! * The pass-through flag keeps the byte as it comes (O1): the original stores the low byte of
//!   its argument.
//! * A `None` hook keeps the argument's bytes (Q-4c3-9 (a)).
//! * The look point is taken by reference where the original takes it in a register (\[D\]).
//! * The thirteen requests are one function over [`DroneRequest`] (a variant per original). Each
//!   original is declared `void` and leaves the look-up's state in the result register (\[D\]);
//!   every caller uses it as the state, so [`request_drone`] returns it. A request that takes a
//!   point or a captor passes it on in the original's register (`$a1`, `$a2`): the variant holds it.

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::PlayersState;
use crate::actors::player::abilities::PlayerPositionWorld;
use crate::actors::player::state_machine::StateTableWorld;
use crate::actors::player::state_machine::form_data::{
    AnimationTable, FormBounds, FormData, fall_die_state, state_animation,
};
use crate::actors::player::state_machine::{WalkPace, set_state};
use crate::actors::player::states::memory::DroneMemory;
use crate::actors::player::{
    DroneMode, Player, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
};
use bt_core::math::vec3::{self, Vec3};
use bt_render::animation::AnimationEvaluator;

/// drone T1. +0x54, 0x4C bytes.
pub struct Drone<W> {
    pub mode: DroneMode,      // +0x00: the request that runs
    pub requested: DroneMode, // +0x01: the request that waits for the drone state
    pub pass_through: u8,     // +0x04 [O1]
    pub rest_on_arrival: u8,  // +0x05 [O1]
    pub duration: f32,        // +0x08
    pub speed: f32,           // +0x0C
    pub target: Vec3,         // +0x10
    /// +0x1C, +0x20: two fields (Q-4c3-9 (a), APPLY_DECISIONS #6); a `None` hook keeps the argument.
    pub on_arrival: Option<fn(&mut W, i32, PlayerSlot)>,
    pub on_arrival_argument: i32,
    pub look_point: Vec3,  // +0x24
    pub drag_kind: u8,     // +0x30
    pub destination: Vec3, // +0x34
    /// +0x40: how hard the bubbled player struggles, 0 to 1 (drone T7; only `bs/drone/bubbled.c` touches it).
    pub bubble_struggle: f32,
    /// +0x44: the animation's duration the struggle shortens (drone T7).
    pub bubble_duration: f32,
    pub captor: Option<MarkerId>, // +0x48
}

impl<W> Default for Drone<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            mode: Default::default(),
            requested: Default::default(),
            pass_through: Default::default(),
            rest_on_arrival: Default::default(),
            duration: Default::default(),
            speed: Default::default(),
            target: Default::default(),
            on_arrival: Default::default(),
            on_arrival_argument: Default::default(),
            look_point: Default::default(),
            drag_kind: Default::default(),
            destination: Default::default(),
            bubble_struggle: Default::default(),
            bubble_duration: Default::default(),
            captor: Default::default(),
        }
    }
}

/// The drone's arrival hook (4c `Drone::on_arrival`, Q-4c3-9).
pub type ArrivalHook<W> = fn(&mut W, i32, PlayerSlot);

impl<W> Drone<W> {
    /// The mode table's byte for the running mode (whether the mode takes hits).
    ///
    /// # Panics
    ///
    /// If the running mode is beyond the table's sixteen rows.
    #[doc(alias = "badrone_entrypoint_1")]
    pub fn mode_property(&self, data: &FormData) -> u8 {
        *data
            .drone_mode_takes_hits
            .get(usize::from(self.mode.0))
            .unwrap_or_else(|| {
                panic!(
                    "drone mode {} is beyond the sixteen of the table",
                    self.mode.0
                )
            })
    }

    /// The mode that runs.
    #[doc(alias = "badrone_entrypoint_3")]
    pub fn mode(&self) -> DroneMode {
        self.mode
    }

    /// Resets what a walk needs: no pass-through, rest on arrival, a duration and a speed of 1, the
    /// target at the origin and no hook (the hook's argument keeps its bytes).
    #[doc(alias = "badrone_entrypoint_5")]
    #[doc(alias = "func_800F497C")]
    pub fn reset_walk(&mut self) {
        self.pass_through = 0;
        self.rest_on_arrival = 1;
        self.duration = 1.0;
        self.target = Vec3::ZERO;
        self.speed = 1.0;
        self.on_arrival = None;
    }

    /// Sets the pass-through flag.
    #[doc(alias = "badrone_entrypoint_10")]
    #[doc(alias = "func_800F49A8")]
    pub fn set_pass_through(&mut self, value: u8) {
        self.pass_through = value;
    }

    /// Sets the hook called on arrival and its argument.
    #[doc(alias = "badrone_entrypoint_11")]
    #[doc(alias = "func_800F49D4")]
    pub fn set_on_arrival(&mut self, hook: Option<ArrivalHook<W>>, argument: i32) {
        self.on_arrival = hook;
        self.on_arrival_argument = argument;
    }

    /// Sets the point the player looks at.
    #[doc(alias = "badrone_entrypoint_33")]
    pub fn set_look_point(&mut self, point: &Vec3) {
        self.look_point = *point;
    }
}

impl<W> Drone<W> {
    /// The point the player looks at (`badrone_entrypoint_2`; the original copies it out).
    #[doc(alias = "badrone_entrypoint_2")]
    pub fn look_point(&self) -> Vec3 {
        self.look_point
    }

    /// Takes the waiting request as the running mode.
    #[doc(alias = "badrone_entrypoint_4")]
    pub fn take_request(&mut self) {
        self.mode = self.requested;
    }

    /// The pass-through flag.
    #[doc(alias = "badrone_entrypoint_7")]
    pub fn pass_through(&self) -> u8 {
        self.pass_through
    }

    /// What a walk asks for: the target, the duration and the speed (`badrone_entrypoint_8`).
    #[doc(alias = "badrone_entrypoint_8")]
    pub fn walk_request(&self) -> (Vec3, f32, f32) {
        (self.target, self.duration, self.speed)
    }

    /// The rest-on-arrival flag.
    #[doc(alias = "badrone_entrypoint_9")]
    pub fn rest_on_arrival(&self) -> u8 {
        self.rest_on_arrival
    }

    /// Sets the rest-on-arrival flag (the original stores the low byte of its argument).
    #[doc(alias = "badrone_entrypoint_12")]
    #[doc(alias = "func_800F4A00")]
    pub fn set_rest_on_arrival(&mut self, value: u8) {
        self.rest_on_arrival = value;
    }

    /// Whether the drone walks (`badrone_entrypoint_31`).
    #[doc(alias = "badrone_entrypoint_31")]
    pub fn is_walking(&self) -> bool {
        self.mode == DroneMode::WALK
    }

    /// Clears the request: nothing waits and nothing runs; the other fields keep their bytes
    /// (`badrone_entrypoint_32` reads the waiting mode after it cleared it).
    #[doc(alias = "badrone_entrypoint_32")]
    pub fn reset(&mut self) {
        self.requested = DroneMode::NONE;
        self.mode = self.requested;
    }
}

/// Calls the arrival hook with its argument and the player (`badrone_entrypoint_6`); nothing is
/// cleared. The hook and the argument are read before the call.
#[doc(alias = "badrone_entrypoint_6")]
pub fn call_on_arrival<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let drone = &world.player_mut(player).drone;
    let (hook, argument) = (drone.on_arrival, drone.on_arrival_argument);
    if let Some(hook) = hook {
        hook(world, argument, player);
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// Moves the target of a walk: stored always; the walk's integrator learns it only if the
    /// drone walks and the integrator is the walk to a point (`badrone_entrypoint_13`).
    #[doc(alias = "badrone_entrypoint_13")]
    #[doc(alias = "func_800F4A2C")]
    pub fn retarget_walk(&mut self, target: &Vec3) {
        self.drone.target = *target;
        if self.drone.mode == DroneMode::WALK && self.physics.mode() == PlayerPhysicsMode::GOTO {
            self.physics.goto.set_destination(target);
        }
    }

    /// Whether the player looks and is not in the water (`badrone_entrypoint_30`).
    #[doc(alias = "badrone_entrypoint_30")]
    pub fn looks_on_land(&self) -> bool {
        self.drone.mode == DroneMode::LOOK && self.in_water() == 0
    }

    /// Holds a drone memory; the old one is dropped (`badronemem_entrypoint_0`).
    #[doc(alias = "badronemem_entrypoint_0")]
    pub fn hold_drone_memory(&mut self, memory: DroneMemory) {
        self.drone_memory = Some(memory);
    }

    /// Lets go of the drone memory (`badronemem_entrypoint_1`, which frees it, and `_3`, which
    /// only clears the slot: the memory is owned).
    #[doc(alias = "badronemem_entrypoint_1")]
    #[doc(alias = "badronemem_entrypoint_3")]
    pub fn release_drone_memory(&mut self) {
        self.drone_memory = None;
    }
}

/// How a walk is asked for (`badrone_entrypoint_14`, `_15`, `_16`).
///
/// Stores the target, the speed and the duration the pace gives, requests the walk and changes
/// to the walk's state. The pace by speed as a duration is the distance in the XZ plane over the speed (`func_800EEFFC`);
/// a speed of 0 with the player on the target is 0 / 0 and gives NaN (outside the domain).
#[doc(alias = "badrone_entrypoint_14")]
#[doc(alias = "func_800F4A58")]
#[doc(alias = "badrone_entrypoint_15")]
#[doc(alias = "func_800F4A8C")]
#[doc(alias = "badrone_entrypoint_16")]
#[doc(alias = "func_800F4AC0")]
pub fn walk_to<W: DroneBounds + PlayerPositionWorld>(
    world: &mut W,
    player: PlayerSlot,
    target: &Vec3,
    pace: WalkPace,
) {
    let (speed, duration) = match pace {
        WalkPace::Speed(speed) => (speed, 0.0),
        WalkPace::Duration(duration) => (0.0, duration),
        WalkPace::SpeedAsDuration(speed) => {
            let position = world.player_position(player);
            let mut delta = Vec3::ZERO;
            vec3::subtract(&mut delta, target, &position);
            (0.0, vec3::length_xz(&delta) / speed)
        }
    };
    let drone = &mut world.player_mut(player).drone;
    vec3::copy(&mut drone.target, target);
    drone.speed = speed;
    drone.duration = duration;
    drone.requested = DroneMode::WALK;
    let state = state_animation(world, player, AnimationTable::Walk).state;
    set_state(world, player, PlayerStateId(i32::from(state)));
}

/// What the drone requests of the world's players: the look-ups of the form tables and the state
/// table (`FormBounds` and `StateTableWorld`, drone T4).
pub trait DroneBounds: FormBounds + StateTableWorld {}
impl<W: FormBounds + StateTableWorld> DroneBounds for W {}

/// drone T3. A request other than a walk. A parameter, not storage: the block keeps its fields
/// and the modes read them later \[O3\].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DroneRequest<'a> {
    /// `badrone_entrypoint_24`.
    Look,
    /// `_26`.
    SuckedUnder,
    /// `_28`; clears the flag 0x19 first.
    Transform,
    /// `_27`.
    Vanish,
    /// `_17`.
    Bitten,
    /// `_20`: the destination and the kind of the drag (the low byte).
    Dragged { to: &'a Vec3, kind: u8 },
    /// `_25`.
    Slide,
    /// `_23`: the point to jump to.
    JumpTo(&'a Vec3),
    /// `_22`: the point the player is fired to.
    FiredTo(&'a Vec3),
    /// `_18`: who bubbled the player.
    Bubbled { by: Option<MarkerId> },
    /// `_19`.
    BubbledAgain,
    /// `_29`.
    WaitForClockwork,
    /// `_21`.
    FallToDeath,
}

/// The table whose state a request hands out.
#[derive(Clone, Copy)]
enum StateSource {
    Walk,
    Bitten,
    FallDie,
}

/// Asks the drone for a mode and hands out the drone state of the player's transformation, which
/// the caller passes to `set_state`: the state of the walk table, except the bitten requests (the
/// bitten table) and the fall to death (the fall-die row). The mode and what it needs are stored
/// first, the wanted mode in `requested`.
#[doc(alias = "func_80800348_badrone")]
#[doc(alias = "badrone_entrypoint_17")]
#[doc(alias = "badrone_entrypoint_18")]
#[doc(alias = "badrone_entrypoint_19")]
#[doc(alias = "badrone_entrypoint_20")]
#[doc(alias = "badrone_entrypoint_21")]
#[doc(alias = "badrone_entrypoint_22")]
#[doc(alias = "badrone_entrypoint_23")]
#[doc(alias = "badrone_entrypoint_24")]
#[doc(alias = "badrone_entrypoint_25")]
#[doc(alias = "badrone_entrypoint_26")]
#[doc(alias = "badrone_entrypoint_27")]
#[doc(alias = "badrone_entrypoint_28")]
#[doc(alias = "badrone_entrypoint_29")]
pub fn request_drone<W: DroneBounds>(
    world: &mut W,
    player: PlayerSlot,
    request: DroneRequest<'_>,
) -> PlayerStateId {
    let (mode, source) = match request {
        DroneRequest::Look => (DroneMode::LOOK, StateSource::Walk),
        DroneRequest::SuckedUnder => (DroneMode::SUCKED_UNDER, StateSource::Bitten),
        DroneRequest::Transform => {
            // The flag 0x19 (the transformation's mark), whose clearing the request owns.
            world
                .player_mut(player)
                .flags
                .clear(PlayerFlagId::SQUASH_IMMUNE);
            (DroneMode::TRANSFORM, StateSource::Walk)
        }
        DroneRequest::Vanish => (DroneMode::VANISH, StateSource::Walk),
        DroneRequest::Bitten => (DroneMode::BITTEN, StateSource::Bitten),
        DroneRequest::Dragged { to, kind } => {
            let drone = &mut world.player_mut(player).drone;
            drone.drag_kind = kind;
            vec3::copy(&mut drone.destination, to);
            (DroneMode::DRAGGED, StateSource::Walk)
        }
        DroneRequest::Slide => (DroneMode::SLIDE, StateSource::Walk),
        DroneRequest::JumpTo(to) => {
            vec3::copy(&mut world.player_mut(player).drone.destination, to);
            (DroneMode::JUMP, StateSource::Walk)
        }
        DroneRequest::FiredTo(to) => {
            vec3::copy(&mut world.player_mut(player).drone.destination, to);
            (DroneMode::FIRED, StateSource::Walk)
        }
        DroneRequest::Bubbled { by } => {
            world.player_mut(player).drone.captor = by;
            (DroneMode::BUBBLED, StateSource::Walk)
        }
        DroneRequest::BubbledAgain => (DroneMode::BUBBLED_AGAIN, StateSource::Walk),
        DroneRequest::WaitForClockwork => (DroneMode::WAIT_FOR_CLOCKWORK, StateSource::Walk),
        DroneRequest::FallToDeath => (DroneMode::FALL_TO_DEATH, StateSource::FallDie),
    };
    world.player_mut(player).drone.requested = mode;
    match source {
        StateSource::Walk => PlayerStateId(i32::from(
            state_animation(world, player, AnimationTable::Walk).state,
        )),
        StateSource::Bitten => PlayerStateId(i32::from(
            state_animation(world, player, AnimationTable::Bitten).state,
        )),
        StateSource::FallDie => fall_die_state(world, player),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::state_machine::form_data::{
        AnimationPair, FallDieProfile, FormProfile, HurtStates, JumpProfile, StateAnimation,
        StepSoundList,
    };

    fn drone(mode: u8) -> Drone<()> {
        Drone {
            mode: DroneMode(mode),
            requested: DroneMode::NONE,
            pass_through: 7,
            rest_on_arrival: 2,
            duration: 5.0,
            speed: 6.0,
            target: Vec3::new(1.0, 2.0, 3.0),
            on_arrival: None,
            on_arrival_argument: 9,
            look_point: Vec3::ZERO,
            drag_kind: 0,
            destination: Vec3::ZERO,
            bubble_struggle: 0.0,
            bubble_duration: 0.0,
            captor: None,
        }
    }

    fn form_data(takes_hits: [u8; DroneMode::COUNT]) -> FormData {
        let animation = StateAnimation {
            state: 0,
            animation: 0,
            duration: 0.0,
        };
        FormData {
            drone_mode_takes_hits: takes_hits,
            step_sound_sets: Vec::new(),
            step_sounds: [StepSoundList {
                set: 0,
                count: 0,
                pitch_offset: 0.0,
            }; FormProfile::COUNT],
            step_sounds_alternate: [StepSoundList {
                set: 0,
                count: 0,
                pitch_offset: 0.0,
            }; FormProfile::COUNT],
            knocked_states: [0; FormProfile::COUNT],
            resting_states: [0; FormProfile::COUNT],
            falling_states: [0; FormProfile::COUNT],
            jumping_states: [0; FormProfile::COUNT],
            hurt_states: [HurtStates {
                hurt: 0,
                death: [0; 2],
            }; FormProfile::COUNT],
            walks_on_ground: [0; FormProfile::COUNT],
            turns_in_rest: [0; FormProfile::COUNT],
            fall_die: [FallDieProfile {
                state: 0,
                animation: 0,
                values: [0.0; 3],
            }; FormProfile::COUNT],
            fired: [animation; FormProfile::COUNT],
            walk: [animation; FormProfile::COUNT],
            transform: [animation; FormProfile::COUNT],
            transform_end: [animation; FormProfile::COUNT],
            look: [animation; FormProfile::COUNT],
            bubbled: [animation; FormProfile::COUNT],
            bitten: [animation; FormProfile::COUNT],
            rest_locked: [animation; FormProfile::COUNT],
            rest_listening: [animation; FormProfile::COUNT],
            rest_waiting: [animation; FormProfile::COUNT],
            slide: [AnimationPair {
                animations: [0; 2],
                durations: [0.0; 2],
            }; FormProfile::COUNT],
            jump: [JumpProfile {
                animation: 0,
                values: [0.0; 2],
            }; FormProfile::COUNT],
        }
    }

    #[test]
    fn mode_property_reads_the_row_of_the_running_mode() {
        let mut takes_hits = [0; DroneMode::COUNT];
        takes_hits[0xB] = 1;
        let data = form_data(takes_hits);
        assert_eq!(drone(0xB).mode_property(&data), 1);
        assert_eq!(drone(0xA).mode_property(&data), 0);
    }

    #[test]
    #[should_panic(expected = "drone mode 16 is beyond the sixteen of the table")]
    fn mode_property_panics_beyond_the_table() {
        drone(16).mode_property(&form_data([0; DroneMode::COUNT]));
    }

    #[test]
    fn reset_walk_keeps_the_argument_of_the_hook() {
        let mut drone = drone(1);
        drone.on_arrival = Some(|_, _, _| {});
        drone.reset_walk();
        assert_eq!(
            (
                drone.pass_through,
                drone.rest_on_arrival,
                drone.duration,
                drone.speed
            ),
            (0, 1, 1.0, 1.0)
        );
        assert_eq!(drone.target, Vec3::ZERO);
        assert!(drone.on_arrival.is_none());
        assert_eq!(drone.on_arrival_argument, 9);
    }

    #[test]
    fn the_setters_store_what_they_are_given() {
        let mut drone = drone(3);
        assert_eq!(drone.mode(), DroneMode::SUCKED_UNDER);
        drone.set_pass_through(0xFF);
        drone.set_on_arrival(None, -4);
        drone.set_look_point(&Vec3::new(4.0, 5.0, 6.0));
        assert_eq!(drone.pass_through, 0xFF);
        assert_eq!(
            (drone.on_arrival.is_none(), drone.on_arrival_argument),
            (true, -4)
        );
        assert_eq!(drone.look_point, Vec3::new(4.0, 5.0, 6.0));
    }

    #[test]
    fn the_request_is_taken_and_cleared() {
        let mut drone = drone(1);
        drone.requested = DroneMode::LOOK;
        drone.take_request();
        assert_eq!(drone.mode(), DroneMode::LOOK);
        drone.reset();
        assert_eq!(
            (drone.mode, drone.requested),
            (DroneMode::NONE, DroneMode::NONE)
        );
        assert_eq!(drone.duration, 5.0);
    }

    #[test]
    fn the_readers_answer_the_fields() {
        let mut drone = drone(1);
        assert!(drone.is_walking());
        assert_eq!(drone.walk_request(), (Vec3::new(1.0, 2.0, 3.0), 5.0, 6.0));
        assert_eq!((drone.pass_through(), drone.rest_on_arrival()), (7, 2));
        drone.set_rest_on_arrival(0xFF);
        assert_eq!(drone.rest_on_arrival(), 0xFF);
        drone.mode = DroneMode::LOOK;
        assert!(!drone.is_walking());
    }
}
