//! A phase oscillator with an eased speed and a sine remap: the "wave" that
//! bobbing and floating actors use for their swaying and pulsing.
//!
//! Ports `overlays/ml/wave.c` (the overlay `mlwave`), all ten functions
//! (`mlwave_entrypoint_0` to `mlwave_entrypoint_9`), in the order of the
//! original. The original keeps the state of one oscillator in seven `f32`
//! that the caller owns (it is a field of the actor's data, at offsets such
//! as `+0x10`, `+0x20` or `+0x3C`, and one actor often holds several); the
//! port models it as the struct [`Wave`] with the functions as methods.
//!
//! | Original | Rust |
//! |---|---|
//! | `mlwave_entrypoint_0` | [`Wave::new`] |
//! | `mlwave_entrypoint_1` | [`Wave::update`] |
//! | `mlwave_entrypoint_2` | [`Wave::randomize_phase`] |
//! | `mlwave_entrypoint_3` | [`Wave::set_target`] |
//! | `mlwave_entrypoint_4` | [`Wave::sample_at`] |
//! | `mlwave_entrypoint_5` | [`Wave::sample`] |
//! | `mlwave_entrypoint_6` | [`Wave::current_fraction`] |
//! | `mlwave_entrypoint_7` | [`Wave::set_fraction`] |
//! | `mlwave_entrypoint_8` | [`Wave::has_crossed`] |
//! | `mlwave_entrypoint_9` | [`Wave::has_crossed_any`] |
//!
//! The oscillator advances a phase (in the unit of the period, usually
//! frames or distance) by its speed times the frame time. The speed eases
//! towards a target speed at a fixed acceleration. [`Wave::sample`] maps the
//! sine of the phase into a range chosen by the caller; [`Wave::has_crossed`]
//! tells whether the phase passed a fraction of the period since the last
//! update (the actors use it to trigger a sound or a change of state at fixed
//! points of the swing).
//!
//! # State
//!
//! The seven words keep the order of the original; the offsets are in the
//! catalogue entry `Wave` (`mapping/types.toml`). [`Wave::new`] sets all of
//! them, so a wave never has an undefined field. The oracle test compares the
//! whole 28 bytes after every call.
//!
//! # What the port takes as arguments
//!
//! - **The frame time.** [`Wave::update`] reads the frame time in seconds
//!   from a global in the original (`func_800D8FF8` of `core2/1EB2840.c`,
//!   which belongs to `bt_core::time`, not ported yet). The port takes it as
//!   the argument `dt`; the caller passes what `func_800D8FF8` returns. The
//!   oracle test sets the global and passes the same value.
//! - **The random stream.** [`Wave::randomize_phase`] draws from the
//!   primary stream of the game (`func_800DC178`). The port takes the
//!   [`Rng`] as an argument instead of reading a global (R-4.1).
//!
//! # Equivalence decisions
//!
//! - **Types of the original.** The prototypes and the callers disagree
//!   about what the functions take. `mlwave_entrypoint_3` is declared with an
//!   `Actor *` (the actor's data, at the wave's address), `mlwave_entrypoint_5`
//!   and `mlwave_entrypoint_9` with an `s32`, `mlwave_entrypoint_7` with an
//!   `f32[3]`, `mlwave_entrypoint_8` with a `u8 *`, and `mlwave_entrypoint_6`
//!   has no declared parameter type. All of them are the pointer to the seven
//!   floats; the port has one type for it. The callers pass the wave inside
//!   the actor's data (`weldarboss.c`, `cablecar.c`, `floater.c`,
//!   `boiler/id.c`, `cactusofstrength.c`).
//! - **`mlwave_entrypoint_3`** writes the target speed and the acceleration.
//!   The C reaches them through a pointer round trip that is needed for the
//!   match (`field + 4` and `field + 5` on an `f32 *`, that is the words at
//!   `+0x10` and `+0x14`); the port names the fields.
//! - **`mlwave_entrypoint_7`** is declared `int` and returns nothing; its
//!   only caller (`weldarboss.c`) declares it `void`. The port returns
//!   nothing.
//! - **`mlwave_entrypoint_5`** is `mlwave_entrypoint_4` with the time 0.0:
//!   the sine of `(0.0 - phase) * radians_per_unit`, so the sine of the
//!   negated phase. It stays a method of its own, [`Wave::sample`], because
//!   four callers (TUs) use it and the time 0.0 is part of its meaning; it calls
//!   [`Wave::sample_at`], which is the equivalence argument. Both have a
//!   specification entry.
//! - **`mlwave_entrypoint_8`** has a branch for each direction of the speed,
//!   and in each a test whether the fractions wrap, with two comparisons per
//!   branch; the C adds redundant tests that the match needs
//!   (`crossed && crossed && crossed`), which the port leaves out. The
//!   mapping's porting note warns about a draft that drops a term in the
//!   branch for a falling phase; the port follows the C, which the oracle
//!   confirms on a grid of all orderings of the three fractions.
//! - **`mlwave_entrypoint_9`** walks a list that ends with -1.0 and has no
//!   length. The port takes a slice and stops at the first -1.0 or at the end
//!   of the slice. The original has no end of the slice: a list without the
//!   marker would run into the data after it. The callers pass the static
//!   tables of the actors (`cablecar.c`), which end with the marker; the
//!   behaviour past the end is not modelled (assumption A).
//! - **Truth values.** `mlwave_entrypoint_8` and `mlwave_entrypoint_9` return
//!   0 or 1 in an `s32`; here `bool`.
//! - **Traps (R-4.5b).** The fractional part of the phase is taken with
//!   [`fmod`], which truncates the quotient `phase / period` and panics where
//!   the console stops the game: a period of zero, or a phase that is
//!   `i32::MAX` periods away. The callers use the periods 100 to 500 and
//!   phases that grow by at most 300 per second, so the limit is out of
//!   reach in any play. [`Wave::update`], [`Wave::randomize_phase`],
//!   [`Wave::current_fraction`], [`Wave::has_crossed`] and
//!   [`Wave::has_crossed_any`] can reach it. A store that the original makes
//!   before the trap is made before the panic here too ([`Wave::randomize_phase`]
//!   stores the phase, then takes the fraction).
//! - **Trig tables.** [`Wave::sample_at`] calls [`sin_radians`], which reads
//!   the installed sine table (D-18); it panics without it.
//! - **Subnormal results (B-10), a deviation.** The console flushes a
//!   subnormal float result to zero, the host keeps it. A wave whose fields
//!   or arguments are just above the smallest normal float can differ in
//!   [`Wave::update`] (the product of the acceleration and the frame time, or
//!   of the speed and the frame time) and in the remaps; the specification
//!   lists which functions the oracle found affected, with the reachability
//!   (`docs/DEVIATIONS.md`, section 5, through the fragment).
//!
//! # Not ported
//!
//! The resident jump stubs `_mlwave_entrypoint_0` to `_mlwave_entrypoint_9`
//! are the overlay linkage the callers go through; the port has no overlays
//! (ARCHITECTURE §5).

use core::f32::consts::TAU;

use crate::math::rng::Rng;
use crate::math::scalar::{approach, fmod, remap_clamped};
use crate::math::trig::sin_radians;

/// The acceleration a new wave gets (`mlwave_entrypoint_0`): how fast the
/// speed eases towards the target speed, in phase units per second squared.
const DEFAULT_ACCELERATION: f32 = 100.0;

/// The marker that ends a list of fractions in [`Wave::has_crossed_any`].
const END_OF_LIST: f32 = -1.0;

/// One oscillator: seven `f32` in the original, owned by the caller.
///
/// Create it with [`Wave::new`], advance it once per frame with
/// [`Wave::update`] and read it with [`Wave::sample`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[doc(alias = "mlwave")]
pub struct Wave {
    /// The phase, in the unit of the period; grows without a wrap (+0x00).
    pub phase: f32,
    /// Radians per unit of phase, 2π / period; 0 for a period of 0 (+0x04).
    pub radians_per_unit: f32,
    /// The length of one swing in units of phase (+0x08).
    pub period: f32,
    /// The current speed, in units of phase per second (+0x0C).
    pub speed: f32,
    /// The speed the current speed eases towards (+0x10).
    pub target_speed: f32,
    /// The change of the speed per second (+0x14).
    pub acceleration: f32,
    /// The position within the period, 0 to 1, as of the last update
    /// (+0x18). [`Wave::has_crossed`] compares it with the current one.
    pub fraction: f32,
}

impl Wave {
    /// A wave at rest at phase 0 with the given period and speed. The target
    /// speed is the speed and the acceleration 100. A
    /// period of 0 gives `radians_per_unit` 0 instead of a division by zero.
    #[doc(alias = "mlwave_entrypoint_0")]
    pub fn new(period: f32, speed: f32) -> Wave {
        Wave {
            phase: 0.0,
            radians_per_unit: if period != 0.0 { TAU / period } else { 0.0 },
            period,
            speed,
            target_speed: speed,
            acceleration: DEFAULT_ACCELERATION,
            fraction: 0.0,
        }
    }

    /// Advances the wave by one frame of `dt` seconds: stores the current
    /// fraction, eases the speed towards the target by `acceleration * dt`
    /// and moves the phase by the new speed times `dt`.
    ///
    /// # Panics
    ///
    /// As [`Wave::current_fraction`].
    #[doc(alias = "mlwave_entrypoint_1")]
    pub fn update(&mut self, dt: f32) {
        self.fraction = self.current_fraction();
        self.speed = approach(self.speed, self.target_speed, self.acceleration * dt);
        self.phase += self.speed * dt;
    }

    /// Sets the phase to a random point of the swing: a random number
    /// between `lo` and `hi` (in periods; the callers pass 0 to 5, 5 to 10
    /// and 3 to 7) times the period. Stores the new fraction.
    ///
    /// # Panics
    ///
    /// As [`Wave::current_fraction`]; the phase is stored before.
    #[doc(alias = "mlwave_entrypoint_2")]
    pub fn randomize_phase(&mut self, rng: &mut Rng, lo: f32, hi: f32) {
        self.phase = rng.next_float_in(lo, hi) * self.period;
        self.fraction = self.current_fraction();
    }

    /// Sets the speed the wave eases towards and how fast it does so.
    #[doc(alias = "mlwave_entrypoint_3")]
    pub fn set_target(&mut self, target_speed: f32, acceleration: f32) {
        self.target_speed = target_speed;
        self.acceleration = acceleration;
    }

    /// The sine of `(time - phase) * radians_per_unit`, mapped from -1..1
    /// into `lo..hi` (clamped; a reversed range is allowed). The pulse
    /// effect of the boiler passes a distance as the `time`.
    ///
    /// # Panics
    ///
    /// If no sine table is installed.
    #[doc(alias = "mlwave_entrypoint_4")]
    pub fn sample_at(&self, time: f32, lo: f32, hi: f32) -> f32 {
        remap_clamped(
            sin_radians((time - self.phase) * self.radians_per_unit),
            -1.0,
            1.0,
            lo,
            hi,
        )
    }

    /// The value of the wave now, mapped into `lo..hi`: [`Wave::sample_at`]
    /// with the time 0.0. The sine is that of the negated phase.
    ///
    /// # Panics
    ///
    /// If no sine table is installed.
    #[doc(alias = "mlwave_entrypoint_5")]
    pub fn sample(&self, lo: f32, hi: f32) -> f32 {
        self.sample_at(0.0, lo, hi)
    }

    /// The position within the period, 0 to 1: the remainder of the phase
    /// by the period, mapped to 0..1 (for a negative phase, from the
    /// negative period, so that it is still 0 to 1).
    ///
    /// # Panics
    ///
    /// If the quotient `phase / period` is not a finite, normal number
    /// within the `i32` range, for example for a period of 0 ([`fmod`],
    /// R-4.5b).
    #[doc(alias = "mlwave_entrypoint_6")]
    pub fn current_fraction(&self) -> f32 {
        let wrapped = fmod(self.phase, self.period);
        let limit = if self.phase < 0.0 {
            -self.period
        } else {
            self.period
        };
        remap_clamped(wrapped, 0.0, limit, 0.0, 1.0)
    }

    /// Puts the wave at a fraction of its period: the phase becomes
    /// `period * fraction` and the stored fraction `fraction`.
    #[doc(alias = "mlwave_entrypoint_7")]
    pub fn set_fraction(&mut self, fraction: f32) {
        self.phase = self.period * fraction;
        self.fraction = fraction;
    }

    /// Whether the wave passed `value` (a fraction of the period, 0 to 1)
    /// since the last [`Wave::update`]: `value` lies between the stored
    /// fraction and the current one, in the direction of the speed. It
    /// handles the wrap from 1 back to 0. The lower end is inclusive for a
    /// rising phase, the upper end for a falling one.
    ///
    /// # Panics
    ///
    /// As [`Wave::current_fraction`].
    #[doc(alias = "mlwave_entrypoint_8")]
    pub fn has_crossed(&self, value: f32) -> bool {
        let previous = self.fraction;
        let current = self.current_fraction();
        if self.speed > 0.0 {
            if previous < current {
                return previous <= value && value < current;
            }
            return previous <= value || value < current;
        }
        if current < previous {
            value <= previous && current < value
        } else {
            value <= previous || current < value
        }
    }

    /// Whether the wave passed any of the fractions in `values`, which
    /// ends at the first -1.0 (or at the end of the slice, see the module
    /// documentation). The first value passed decides: later ones are not
    /// asked.
    ///
    /// # Panics
    ///
    /// As [`Wave::current_fraction`], when the list is not empty.
    #[doc(alias = "mlwave_entrypoint_9")]
    pub fn has_crossed_any(&self, values: &[f32]) -> bool {
        values
            .iter()
            .take_while(|value| **value != END_OF_LIST)
            .any(|value| self.has_crossed(*value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::trig::{SINE_TABLE_LEN, SineTable};

    /// Installs the sine table of the tests: `f32::sin`, with the quarter
    /// points exact. The same table as the tests of `trig` and `scalar`
    /// install (a second, different table would be refused); not the game's
    /// table.
    fn install_synthetic_sine() {
        let words: Vec<u32> = (0..SINE_TABLE_LEN)
            .map(|k| {
                let exact = match k {
                    0 | 1024 => Some(0.0),
                    512 => Some(1.0),
                    1536 => Some(-1.0),
                    _ => None,
                };
                exact
                    .unwrap_or_else(|| (k as f32 * TAU / SINE_TABLE_LEN as f32).sin())
                    .to_bits()
            })
            .collect();
        SineTable::from_words(&words).unwrap().install();
    }

    #[test]
    fn a_new_wave_sets_every_field() {
        let wave = Wave::new(100.0, 30.0);
        assert_eq!(wave.phase, 0.0);
        assert_eq!(wave.radians_per_unit, 6.2831855 / 100.0);
        assert_eq!(wave.period, 100.0);
        assert_eq!(wave.speed, 30.0);
        assert_eq!(wave.target_speed, 30.0);
        assert_eq!(wave.acceleration, 100.0);
        assert_eq!(wave.fraction, 0.0);
        // A period of zero does not divide.
        assert_eq!(Wave::new(0.0, 5.0).radians_per_unit, 0.0);
    }

    #[test]
    fn the_speed_eases_towards_the_target() {
        let mut wave = Wave::new(100.0, 0.0);
        wave.set_target(10.0, 20.0);
        assert_eq!(wave.target_speed, 10.0);
        assert_eq!(wave.acceleration, 20.0);
        wave.update(0.25);
        // 20 * 0.25 = 5 per frame towards 10; the phase moves by the new speed.
        assert_eq!(wave.speed, 5.0);
        assert_eq!(wave.phase, 1.25);
        wave.update(0.25);
        wave.update(0.25);
        assert_eq!(wave.speed, 10.0);
    }

    #[test]
    fn update_stores_the_fraction_of_the_phase_before_the_step() {
        let mut wave = Wave::new(100.0, 50.0);
        wave.phase = 25.0;
        wave.update(1.0);
        assert_eq!(wave.fraction, 0.25);
        assert_eq!(wave.phase, 75.0);
    }

    #[test]
    fn the_fraction_wraps_by_the_period_for_either_sign() {
        let mut wave = Wave::new(100.0, 1.0);
        wave.phase = 250.0;
        assert_eq!(wave.current_fraction(), 0.5);
        wave.phase = -250.0;
        assert_eq!(wave.current_fraction(), 0.5);
        wave.set_fraction(0.25);
        assert_eq!(wave.phase, 25.0);
        assert_eq!(wave.fraction, 0.25);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn a_period_of_zero_stops_the_game_like_the_original() {
        Wave::new(0.0, 1.0).current_fraction();
    }

    #[test]
    fn a_random_phase_is_a_number_of_periods() {
        let mut rng = Rng::new();
        let mut wave = Wave::new(100.0, 1.0);
        wave.randomize_phase(&mut rng, 0.0, 5.0);
        assert!((0.0..500.0).contains(&wave.phase));
        assert_eq!(wave.fraction, wave.current_fraction());
    }

    #[test]
    fn the_sample_maps_the_sine_into_the_range() {
        install_synthetic_sine();
        // A quarter of a period of 100 is a quarter turn: the sine is 1.
        let mut wave = Wave::new(100.0, 1.0);
        wave.phase = -25.0;
        assert_eq!(wave.sample(-3.0, 3.0), 3.0);
        // Read at the time -50 instead: a quarter turn back, the sine is -1.
        assert_eq!(wave.sample_at(-50.0, 0.0, 10.0), 0.0);
        // A reversed range maps the other way round.
        assert_eq!(wave.sample(3.0, -3.0), -3.0);
        // Phase 0 at the time 0: sin 0 is in the middle of the range.
        wave.phase = 0.0;
        assert_eq!(wave.sample(0.0, 255.0), 127.5);
    }

    /// A wave moving up with the given stored fraction and current fraction.
    fn rising(previous: f32, current: f32) -> Wave {
        let mut wave = Wave::new(100.0, 1.0);
        wave.fraction = previous;
        wave.phase = current * 100.0;
        wave
    }

    #[test]
    fn a_rising_wave_crosses_between_the_two_fractions() {
        let wave = rising(0.25, 0.5);
        assert!(wave.has_crossed(0.25));
        assert!(wave.has_crossed(0.375));
        assert!(!wave.has_crossed(0.5));
        assert!(!wave.has_crossed(0.75));
        assert!(!wave.has_crossed(0.0));
    }

    #[test]
    fn a_rising_wave_crosses_over_the_wrap() {
        let wave = rising(0.875, 0.125);
        assert!(wave.has_crossed(0.9375));
        assert!(wave.has_crossed(0.0));
        assert!(wave.has_crossed(0.875));
        assert!(!wave.has_crossed(0.125));
        assert!(!wave.has_crossed(0.5));
    }

    #[test]
    fn a_falling_wave_crosses_the_other_way() {
        let mut wave = rising(0.5, 0.25);
        wave.speed = -1.0;
        assert!(wave.has_crossed(0.5));
        assert!(wave.has_crossed(0.375));
        assert!(!wave.has_crossed(0.25));
        assert!(!wave.has_crossed(0.75));
        // Over the wrap, from 0.125 down past 0 to 0.875.
        let mut wrapping = rising(0.125, 0.875);
        wrapping.speed = -1.0;
        assert!(wrapping.has_crossed(0.0625));
        assert!(wrapping.has_crossed(0.9375));
        assert!(wrapping.has_crossed(0.125));
        assert!(!wrapping.has_crossed(0.875));
        assert!(!wrapping.has_crossed(0.5));
    }

    #[test]
    fn a_list_ends_at_the_marker() {
        let wave = rising(0.25, 0.5);
        assert!(wave.has_crossed_any(&[0.9, 0.3, -1.0]));
        assert!(!wave.has_crossed_any(&[0.9, 0.6, -1.0, 0.3]));
        assert!(!wave.has_crossed_any(&[-1.0, 0.3]));
        assert!(!wave.has_crossed_any(&[]));
        // Without a marker the slice ends the list.
        assert!(wave.has_crossed_any(&[0.9, 0.3]));
    }
}
