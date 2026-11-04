//! The game's random number generator: two independent linear congruential
//! streams, with helpers for floats in [0, 1), ranges and probabilities, and
//! a save and restore of both seeds.
//!
//! Ports `core2/1EB5980.c`, all 13 functions (`func_800DC090` to
//! `func_800DC354`). The generators and their seed handling are exact
//! (R-4.7): saves and replays depend on the sequence.
//!
//! # State
//!
//! The four seed words of the original (two streams and their saved copies)
//! are the fields of [`Rng`]. All four start at zero, as in the original,
//! where they are uninitialised globals. The secondary stream is never
//! seeded: it starts at zero and changes only by drawing and by
//! [`Rng::restore_seeds`].
//!
//! # Constants from initialised data
//!
//! The float construction reads two words that the original declares as
//! initialised data: the bit pattern of 1.0 and the mantissa mask. Both are
//! values of the IEEE 754 single format, not game content, and the author
//! approved writing them as code (R-1.10a, `docs/ROM_CONTENT_EXCEPTIONS.md`).
//! They are derived from the format here, not copied: [`ONE_BITS`] and
//! [`MANTISSA_MASK`]. The oracle test checks them against the build.
//!
//! # Equivalence decisions
//!
//! - The two streams run the same code in the original (one copy of each
//!   helper per stream). Here [`Stream`] holds it once. Equivalent: the
//!   copies differ only in the seed they use and in the operand order of one
//!   multiplication (`range * unit` against `unit * range`), which gives the
//!   same result in IEEE 754; NaN cannot occur there because both operands
//!   are finite.
//! - The probability tests return `int` 0 or 1 in the original; here `bool`.

use crate::math::float::truncate_to_i32;

/// Multiplier of the LCG.
const MULTIPLIER: u32 = 0x0019_660D;
/// Increment of the LCG.
const INCREMENT: u32 = 0x3C6E_F35F;
/// The seed [`Rng::reset_primary`] sets.
pub const DEFAULT_PRIMARY_SEED: u32 = 0x00EA_A0C7;

/// ORed into the masked seed: the bit pattern of 1.0, so the result is a
/// float in [1, 2) (R-1.10a).
#[doc(alias = "D_8011B9A0")]
pub const ONE_BITS: u32 = 1.0f32.to_bits();

/// Selects the random bits of the seed: the 23 mantissa bits of an `f32`
/// (R-1.10a).
#[doc(alias = "D_8011B9A4")]
pub const MANTISSA_MASK: u32 = (1 << (f32::MANTISSA_DIGITS - 1)) - 1;

/// One LCG stream: `seed = seed * 0x19660D + 0x3C6EF35F` (mod 2^32).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stream {
    pub seed: u32,
}

impl Stream {
    /// Advances the stream and returns the new seed.
    pub fn next_u32(&mut self) -> u32 {
        self.seed = self.seed.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT);
        self.seed
    }

    /// A float in [0, 1): the new seed's masked bits as the mantissa of a
    /// float in [1, 2), minus 1.0.
    pub fn next_unit(&mut self) -> f32 {
        let raw = self.next_u32();
        f32::from_bits((MANTISSA_MASK & raw) | ONE_BITS) - 1.0
    }

    /// `(i32)((f32)(hi - lo) * unit + (f32)lo)`. The difference wraps like
    /// the original's 32-bit subtraction.
    ///
    /// # Panics
    ///
    /// When the sum is outside the `i32` range, where the original stops
    /// the game ([`truncate_to_i32`]). That needs `hi` or `lo` near the
    /// limits of `i32`; the callers in the original pass small constants
    /// or 16-bit fields.
    pub fn next_int_in(&mut self, lo: i32, hi: i32) -> i32 {
        let unit = self.next_unit();
        let range = hi.wrapping_sub(lo) as f32;
        truncate_to_i32(range * unit + lo as f32)
    }

    /// `unit * (hi - lo) + lo`, in this order.
    pub fn next_float_in(&mut self, lo: f32, hi: f32) -> f32 {
        self.next_unit() * (hi - lo) + lo
    }

    /// True with probability `chance`: a draw below `chance`.
    pub fn next_chance(&mut self, chance: f32) -> bool {
        self.next_unit() < chance
    }
}

/// The random state of the game (`D_8012C7F0` to `D_8012C7FC`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[doc(alias = "D_8012C7F0")]
#[doc(alias = "D_8012C7F4")]
pub struct Rng {
    /// Stream 0, used by most callers (`D_8012C7F0`).
    pub primary: Stream,
    /// Stream 1, used by a few callers (`D_8012C7F4`).
    pub secondary: Stream,
    /// The seeds saved by [`Rng::save_seeds`] (`D_8012C7F8`, `D_8012C7FC`).
    pub saved_primary: u32,
    pub saved_secondary: u32,
}

impl Rng {
    /// The state at boot: every seed zero.
    pub fn new() -> Rng {
        Rng::default()
    }

    /// Advances the primary stream and returns the new seed.
    #[doc(alias = "func_800DC090")]
    pub fn next_u32(&mut self) -> u32 {
        self.primary.next_u32()
    }

    /// A float in [0, 1) from the primary stream.
    #[doc(alias = "func_800DC0C0")]
    pub fn next_unit(&mut self) -> f32 {
        self.primary.next_unit()
    }

    /// An integer from `lo` towards `hi` (primary stream); see
    /// [`Stream::next_int_in`].
    ///
    /// The original's header declares the return type as `u8`, but the
    /// function returns the full word, and callers use the register as it
    /// comes back (IDO leaves narrowing a return value to the callee): the
    /// mole's dialog, for example, draws message ids around 0xD70 with it.
    #[doc(alias = "func_800DC128")]
    pub fn next_int_in(&mut self, lo: i32, hi: i32) -> i32 {
        self.primary.next_int_in(lo, hi)
    }

    /// A float between `lo` and `hi` (primary stream).
    #[doc(alias = "func_800DC178")]
    pub fn next_float_in(&mut self, lo: f32, hi: f32) -> f32 {
        self.primary.next_float_in(lo, hi)
    }

    /// A float in [0, 1) from the secondary stream.
    #[doc(alias = "func_800DC1AC")]
    pub fn next_secondary_unit(&mut self) -> f32 {
        self.secondary.next_unit()
    }

    /// An integer from `lo` towards `hi` (secondary stream).
    #[doc(alias = "func_800DC214")]
    pub fn next_secondary_int_in(&mut self, lo: i32, hi: i32) -> i32 {
        self.secondary.next_int_in(lo, hi)
    }

    /// A float between `lo` and `hi` (secondary stream).
    #[doc(alias = "func_800DC264")]
    pub fn next_secondary_float_in(&mut self, lo: f32, hi: f32) -> f32 {
        self.secondary.next_float_in(lo, hi)
    }

    /// True with probability `chance` (primary stream).
    #[doc(alias = "func_800DC298")]
    pub fn chance(&mut self, chance: f32) -> bool {
        self.primary.next_chance(chance)
    }

    /// True with probability `chance` (secondary stream).
    #[doc(alias = "func_800DC2D4")]
    pub fn secondary_chance(&mut self, chance: f32) -> bool {
        self.secondary.next_chance(chance)
    }

    /// Sets the primary stream to [`DEFAULT_PRIMARY_SEED`].
    #[doc(alias = "func_800DC310")]
    pub fn reset_primary(&mut self) {
        self.primary.seed = DEFAULT_PRIMARY_SEED;
    }

    /// Sets the primary seed. The original is declared `int` but returns
    /// nothing; its only caller ignores the result.
    #[doc(alias = "func_800DC324")]
    pub fn set_primary_seed(&mut self, seed: u32) {
        self.primary.seed = seed;
    }

    /// Saves both seeds.
    #[doc(alias = "func_800DC330")]
    pub fn save_seeds(&mut self) {
        self.saved_primary = self.primary.seed;
        self.saved_secondary = self.secondary.seed;
    }

    /// Restores both seeds saved by [`Rng::save_seeds`].
    #[doc(alias = "func_800DC354")]
    pub fn restore_seeds(&mut self) {
        self.primary.seed = self.saved_primary;
        self.secondary.seed = self.saved_secondary;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lcg_step() {
        let mut stream = Stream { seed: 1 };
        assert_eq!(stream.next_u32(), 0x0019_660D + 0x3C6E_F35F);
    }

    #[test]
    fn unit_is_in_zero_to_one() {
        let mut stream = Stream { seed: 0x1234_5678 };
        for _ in 0..1000 {
            let unit = stream.next_unit();
            assert!((0.0..1.0).contains(&unit), "{unit}");
        }
    }

    #[test]
    fn save_and_restore() {
        let mut rng = Rng::new();
        rng.reset_primary();
        rng.next_secondary_unit();
        rng.save_seeds();
        let (a, b) = (rng.next_u32(), rng.next_secondary_unit());
        rng.restore_seeds();
        assert_eq!((rng.next_u32(), rng.next_secondary_unit()), (a, b));
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn int_in_near_the_limit_traps() {
        // The seed whose next value is 0x007F_FFFF: the next unit is the
        // largest float below 1.
        let mut stream = Stream {
            seed: 0x007F_FFFFu32
                .wrapping_sub(INCREMENT)
                .wrapping_mul(inverse(MULTIPLIER)),
        };
        stream.next_int_in(0x7FFF_FF00, 0x7FFF_FFFF);
    }

    fn inverse(a: u32) -> u32 {
        let mut x = a;
        for _ in 0..5 {
            x = x.wrapping_mul(2u32.wrapping_sub(a.wrapping_mul(x)));
        }
        x
    }
}
