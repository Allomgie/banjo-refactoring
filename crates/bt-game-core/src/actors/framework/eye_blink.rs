//! The eye blink of scripted characters (`overlays/ch/blink.c`): wave 4a,
//! group 1 (`presentation.md`, part `sound_shadow` of the rest).
//!
//! A character that blinks owns an [`EyeBlink`]: two eyelid values that
//! move towards targets along a table of timed steps, started at a random
//! step after a random delay. Each frame [`EyeBlink::update`] runs the
//! steps and the ramps, and [`apply_eye_blink`] selects the model parts
//! (the eyes' texture frames) from the first value.
//!
//! Ports `chblink_entrypoint_0` to `_4`, `func_808000CC_chblink` and
//! `func_80800118_chblink` (the TU's seven functions).
//!
//! - **\[E\]** The original keeps the blink in a block of the movable heap
//!   (0x2C bytes) behind a 16-bit handle (`chblink_entrypoint_1` makes it,
//!   `_3` frees it, `_2` and `_4` look it up). The handle disappears
//!   (D-20): the character owns the value, [`EyeBlink::new`] makes it and
//!   [`EyeBlink::free`] ends it. The block's word at +0x20 is never read or
//!   written by the TU and has no field.
//! - **\[E\]** The original's helper `func_80800118_chblink` reads the frame
//!   step itself, as does `_2` just before it; both read the same value, so
//!   [`EyeBlink::advance`] takes it as a parameter.
//! - **\[E\]** `D_80800430_chblink` (the table of timed steps, 21 entries
//!   of 16 bytes, the last one an end marker) and `D_80800580_chblink` (the
//!   four eye sets) are initialised data of the overlay, hence ROM content
//!   (R-1.10): [`BlinkTables`] holds them, filled by the world that loads
//!   the overlay.
//! - **\[A\]** [`EyeBlink::mode`] is stored and never read by this TU (`1`
//!   after a sequence that does not repeat, `2` at the start; the callers of
//!   wave 5 know what it means, Q-g1-7); it stays the raw `i32` of the
//!   original (O2).

use super::world::ModelRenderWorld;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::rng::Rng;
use bt_core::math::scalar::{abs_f32, lerp};
use bt_core::time::FrameTime;

/// One step of the blink table (16 bytes in the original): a delay, the
/// eye value it moves and what it moves it to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlinkStep {
    /// The time the step takes, in seconds (+0x00): the timer is set to it
    /// when the step before has run out.
    pub delay: f32,
    /// Which of the two eye values the step sets (+0x04; a byte), or
    /// [`BlinkStep::END`] for the marker that closes the table.
    pub value: u8,
    /// The value's new target (+0x08).
    pub target: f32,
    /// The time to reach the target, in seconds (+0x0C); 0 makes the value
    /// jump.
    pub ramp: f32,
}

impl BlinkStep {
    /// The `value` of the marker that ends the table.
    pub const END: u8 = 2;
}

/// A row of the eye sets (`D_80800580_chblink`, 12 bytes): which model parts
/// are the two eyes and how many frames their texture has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EyeSet {
    /// The model part of each eye; `-1` for an eye the character does not
    /// have.
    pub parts: [i32; 2],
    /// The number of texture frames the blink moves through.
    pub frames: i32,
}

/// The overlay's two tables (ROM content, loaded by the world).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlinkTables {
    /// The timed steps, the end marker ([`BlinkStep::END`]) included
    /// (`D_80800430_chblink`).
    pub steps: Vec<BlinkStep>,
    /// The eye sets (`D_80800580_chblink`), indexed by [`EyeBlink::eye_set`].
    pub eye_sets: Vec<EyeSet>,
}

/// A character's eye blink (the block `chblink_entrypoint_1` allocates).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EyeBlink {
    /// The two eyelid values (+0x00).
    pub values: [f32; 2],
    /// The values' targets (+0x08).
    pub targets: [f32; 2],
    /// The speeds the values move at, in value per second (+0x10).
    pub speeds: [f32; 2],
    /// The time left in the current step (+0x18).
    pub timer: f32,
    /// The index of the current step in the table (+0x1C).
    pub step: i32,
    /// The row of the eye sets (+0x24).
    pub eye_set: i32,
    /// The raw mode word (+0x28): see the module's \[A\].
    pub mode: i32,
}

impl EyeBlink {
    /// The mode a new blink starts in.
    pub const RUNNING: i32 = 2;
    /// The mode of a blink whose sequence ended without a repeat.
    pub const ENDED: i32 = 1;

    /// Restarts the sequence at a random step after a random delay (0 to 5
    /// seconds), and stores the mode: the delay is drawn first, then the
    /// step (0 up to the table's 20 steps).
    #[doc(alias = "chblink_entrypoint_0")]
    pub fn restart(&mut self, rng: &mut Rng, mode: i32) {
        self.mode = mode;
        self.timer = rng.next_float_in(0.0, 5.0);
        self.step = rng.next_int_in(0, 0x14);
    }

    /// Makes the blink of a character with the eye set, values and targets
    /// and speeds 0, started like [`restart`](Self::restart) in
    /// [`RUNNING`](Self::RUNNING) mode.
    #[doc(alias = "chblink_entrypoint_1")]
    pub fn new(rng: &mut Rng, eye_set: i32) -> EyeBlink {
        let mut blink = EyeBlink {
            eye_set,
            ..EyeBlink::default()
        };
        blink.restart(rng, Self::RUNNING);
        blink
    }

    /// Sets the target of an eye value: with a ramp the speed that reaches
    /// it in that time, without one (a ramp of 0) the value jumps to it.
    ///
    /// # Panics
    ///
    /// If `value` is not 0 or 1 (a step of the table with another value than
    /// the end marker is read by the original as an offset into the
    /// block's other fields; the table of the game has none).
    #[doc(alias = "func_808000CC_chblink")]
    pub fn set_target(&mut self, value: usize, target: f32, ramp: f32) {
        assert!(value < 2, "a blink step moves the value 0 or 1");
        self.targets[value] = target;
        if ramp != 0.0 {
            self.speeds[value] = (self.targets[value] - self.values[value]) / ramp;
        } else {
            self.values[value] = self.targets[value];
        }
    }

    /// Advances the sequence by the frame's time step: while time is left,
    /// the timer runs down; when it runs out, the step sets its target, and
    /// the next step starts with the time that was left over. A table that
    /// ends is run again from its first step (`repeat`) or ends the blink
    /// with a restart in [`ENDED`](Self::ENDED) mode (and the rest of the
    /// time step is dropped).
    ///
    /// # Panics
    ///
    /// If the current step lies beyond the table, or its value is not 0 or 1
    /// (see [`set_target`](Self::set_target)). The first step is drawn up to
    /// 0x13, so a table of 21 entries with the marker last holds every
    /// start.
    #[doc(alias = "func_80800118_chblink")]
    pub fn advance(&mut self, rng: &mut Rng, steps: &[BlinkStep], repeat: bool, delta: f32) {
        let mut remaining = delta;
        while remaining > 0.0 {
            self.timer -= remaining;
            if self.timer > 0.0 {
                break;
            }
            remaining = abs_f32(self.timer);
            let index = usize::try_from(self.step).expect("a blink step is not negative");
            let step = steps[index];
            self.set_target(usize::from(step.value), step.target, step.ramp);
            let mut next = steps[index + 1];
            if next.value == BlinkStep::END {
                if !repeat {
                    self.restart(rng, Self::ENDED);
                    break;
                }
                next = steps[0];
                self.step = 0;
            } else {
                self.step += 1;
            }
            self.timer = next.delay;
        }
    }

    /// Runs the blink for a frame: the steps ([`advance`](Self::advance),
    /// repeating), then each value one step of its speed towards its
    /// target, stopping at the target.
    ///
    /// # Panics
    ///
    /// As [`advance`](Self::advance).
    #[doc(alias = "chblink_entrypoint_2")]
    pub fn update(&mut self, rng: &mut Rng, tables: &BlinkTables, time: &FrameTime) {
        let delta = time.delta();
        self.advance(rng, &tables.steps, true, delta);
        for i in 0..2 {
            if self.targets[i] != self.values[i] {
                self.values[i] += self.speeds[i] * delta;
                let passed = (0.0 < self.speeds[i] && self.targets[i] < self.values[i])
                    || (self.speeds[i] < 0.0 && self.values[i] < self.targets[i]);
                if passed {
                    self.values[i] = self.targets[i];
                }
            }
        }
    }

    /// Ends the blink (the original frees the block's handle; the character
    /// drops the value).
    #[doc(alias = "chblink_entrypoint_3")]
    pub fn free(self) {}
}

/// Selects the model parts of the eyes for the blink's first value: each
/// eye of the eye set that the character has gets the texture frame the
/// first value picks between the first frame and the set's last. Both eyes
/// use value 0.
///
/// # Panics
///
/// If the blink's eye set is not a row of the table, and as
/// [`truncate_to_i32`] (the frame's conversion).
#[doc(alias = "chblink_entrypoint_4")]
pub fn apply_eye_blink<W: ModelRenderWorld>(world: &mut W, blink: &EyeBlink, tables: &BlinkTables) {
    let index = usize::try_from(blink.eye_set).expect("an eye set is not negative");
    let set = tables.eye_sets[index];
    for part in set.parts {
        if part != -1 {
            let frame = truncate_to_i32(lerp(blink.values[0], 1.0, set.frames as f32));
            world.set_part_selector(part, frame);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(delay: f32, value: u8, target: f32, ramp: f32) -> BlinkStep {
        BlinkStep {
            delay,
            value,
            target,
            ramp,
        }
    }

    fn table() -> Vec<BlinkStep> {
        vec![
            step(1.0, 0, 1.0, 0.5),
            step(0.5, 1, 0.0, 0.0),
            step(0.0, BlinkStep::END, 0.0, 0.0),
        ]
    }

    #[test]
    fn a_new_blink_starts_running_with_a_random_timer_and_step() {
        let mut rng = Rng::default();
        let blink = EyeBlink::new(&mut rng, 3);
        assert_eq!(blink.eye_set, 3);
        assert_eq!(blink.mode, EyeBlink::RUNNING);
        assert_eq!(blink.values, [0.0; 2]);
        assert_eq!(blink.targets, [0.0; 2]);
        assert_eq!(blink.speeds, [0.0; 2]);
        let mut again = Rng::default();
        let timer = again.next_float_in(0.0, 5.0);
        let step = again.next_int_in(0, 0x14);
        assert_eq!((blink.timer, blink.step), (timer, step));
    }

    #[test]
    fn a_ramp_of_zero_jumps_and_another_sets_the_speed() {
        let mut blink = EyeBlink {
            values: [0.25, 0.5],
            ..EyeBlink::default()
        };
        blink.set_target(0, 1.0, 0.5);
        assert_eq!(
            (blink.targets[0], blink.speeds[0], blink.values[0]),
            (1.0, 1.5, 0.25)
        );
        blink.set_target(1, 0.0, 0.0);
        assert_eq!((blink.targets[1], blink.values[1]), (0.0, 0.0));
        assert_eq!(blink.speeds[1], 0.0);
    }

    #[test]
    #[should_panic(expected = "a blink step moves the value 0 or 1")]
    fn a_step_for_another_value_panics() {
        EyeBlink::default().set_target(2, 1.0, 1.0);
    }

    #[test]
    fn the_sequence_runs_its_steps_and_repeats_or_ends() {
        let steps = table();
        let mut rng = Rng::default();
        let mut blink = EyeBlink {
            timer: 0.25,
            ..EyeBlink::default()
        };
        // Not run out yet.
        blink.advance(&mut rng, &steps, true, 0.125);
        assert_eq!((blink.timer, blink.step), (0.125, 0));
        // Runs step 0 out with 0.125 left over, which the next step takes.
        blink.advance(&mut rng, &steps, true, 0.25);
        assert_eq!((blink.step, blink.timer), (1, 0.5 - 0.125));
        assert_eq!(blink.targets[0], 1.0);
        // The last step before the marker: repeats from the first step.
        blink.advance(&mut rng, &steps, true, 1.0);
        assert_eq!(blink.step, 0);
        assert_eq!(blink.values[1], 0.0);
        // Without a repeat the blink restarts in the ended mode.
        let mut blink = EyeBlink {
            timer: 0.0625,
            step: 1,
            ..EyeBlink::default()
        };
        let mut same = rng.clone();
        blink.advance(&mut rng, &steps, false, 1.0);
        assert_eq!(blink.mode, EyeBlink::ENDED);
        assert_eq!(blink.timer, same.next_float_in(0.0, 5.0));
        assert_eq!(blink.step, same.next_int_in(0, 0x14));
    }

    #[test]
    fn a_step_beyond_the_table_panics() {
        let steps = table();
        let mut blink = EyeBlink {
            timer: 0.0,
            step: 2,
            ..EyeBlink::default()
        };
        let result = std::panic::catch_unwind(move || {
            blink.advance(&mut Rng::default(), &steps, true, 1.0);
        });
        assert!(result.is_err());
    }

    #[test]
    fn a_value_stops_at_its_target() {
        let tables = BlinkTables {
            steps: table(),
            eye_sets: vec![],
        };
        let time = FrameTime::from_parts(0.5, 30);
        let mut rng = Rng::default();
        let mut blink = EyeBlink {
            timer: 100.0,
            targets: [1.0, 0.0],
            speeds: [100.0, 0.0],
            ..EyeBlink::default()
        };
        blink.update(&mut rng, &tables, &time);
        assert_eq!(blink.values[0], 1.0);
        blink.targets[0] = 0.0;
        blink.speeds[0] = -100.0;
        blink.update(&mut rng, &tables, &time);
        assert_eq!(blink.values[0], 0.0);
    }
}
