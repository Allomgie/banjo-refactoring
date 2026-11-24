//! The drone state's request (`Drone`, `ba/drone`, `overlays/ba/drone.c`) and its functions.
//!
//! The block at +0x54 of a player holds what the game asks of a player it drives: the mode that
//! runs, the mode that waits, and what a walk needs. This step (4c K0-a) ports the accessors and
//! setters of the block: [`Drone::mode_property`] (`badrone_entrypoint_1`), [`Drone::mode`]
//! (`_3`), [`Drone::reset_walk`] (`_5`), [`Drone::set_pass_through`] (`_10`),
//! [`Drone::set_on_arrival`] (`_11`) and [`Drone::set_look_point`] (`_33`). The requests and the
//! other accessors belong to later steps.
//!
//! Equivalence decisions:
//!
//! * A mode beyond the sixteen rows of the mode table panics (Q-4c3-6): the original reads beside
//!   the table.
//! * The pass-through flag keeps the byte as it comes (O1): the original stores the low byte of
//!   its argument.
//! * A `None` hook keeps the argument's bytes (Q-4c3-9 (a)).
//! * The look point is taken by reference where the original takes it in a register (\[D\]).

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::DroneMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::state_machine::form_data::FormData;
use bt_core::math::vec3::Vec3;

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
    pub look_point: Vec3,         // +0x24
    pub drag_kind: u8,            // +0x30
    pub destination: Vec3,        // +0x34
    pub unknown_40: [u8; 8],      // +0x40: the bubbled mode's (4d, group S1)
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
            unknown_40: Default::default(),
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
    pub fn set_pass_through(&mut self, value: u8) {
        self.pass_through = value;
    }

    /// Sets the hook called on arrival and its argument.
    #[doc(alias = "badrone_entrypoint_11")]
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
            unknown_40: [0; 8],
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
}
