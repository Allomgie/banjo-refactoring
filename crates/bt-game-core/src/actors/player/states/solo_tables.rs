//! `actors::player::states::solo_tables`: the overlay data of the solo backpack and torpedo states
//! (the plan's T3 `SoloStateTables` of group s4/kazooie).
//!
//! The tables are ROM content (the initialised data of `bs/kaz/still.c`, `bs/ban/snooze.c`,
//! `bs/taxi.c`, `bs/kaz/torpedo.c`, `bs/kaz/shock.c` and `bs/kaz/wingwhack.c`): the world loads
//! them once and hands them out through [`SoloStateTablesWorld`]; no value of any of them is
//! written in the code or in its tests (the specifications declare each word as ROM input). The
//! plan's root `StateTables` of group s1 is not on main: when it arrives it gets a field of this
//! type and the one method of the trait moves with it.

use bt_core::math::curve_lookup::CurvePoint;

use crate::actors::framework::world::SoundScriptRef;

/// The number of points of the ground wing whack's speed curve.
pub const WING_WHACK_CURVE_POINTS: usize = 44;

/// The data tables of the solo states, each named by the symbol it is loaded from.
#[derive(Clone, Debug, PartialEq)]
pub struct SoloStateTables {
    /// `D_808008A0_bskazstill` (four bytes): the idle mode of each step of Kazooie's fidget cycle.
    pub kazooie_fidgets: [u8; 4],
    /// `D_80800A60_bsbansnooze` (three points): the snooze pack's crawl speed over the animation's
    /// time.
    pub snooze_crawl_curve: [CurvePoint; 3],
    /// `D_808020D0_bstaxi`, `D_808020F0_bstaxi`, `D_80802110_bstaxi`: the taxi pack's three drop-off
    /// sound scripts (the registry's references to them).
    pub taxi_drop_sounds: [SoundScriptRef; 3],
    /// `D_80802140_bstaxi` (72 bytes): the taxi pack's hover particle script.
    pub taxi_hover_particles: [i16; 36],
    /// `D_80801770_bskaztorpedo` (29 words): the particle script of the burst where the torpedo's
    /// return ends.
    pub torpedo_rejoin_particles: [i32; 29],
    /// `D_808017F4_bskaztorpedo`, `D_80801824_bskaztorpedo`, `D_80801854_bskaztorpedo` (12 words
    /// each): the particle scripts of the boost's three bursts, in the order they run.
    pub torpedo_boost_particles: [[i32; 12]; 3],
    /// `D_80800770_bskazshock` (13 words): the particle script of the shock spring pad's sparks.
    pub shock_sparks: [i32; 13],
    /// `D_80800A80_bskazwingwhack` (14 words): the particle script of the wing whack's trail.
    pub wing_trail: [i32; 14],
    /// `D_80800920_bskazwingwhack` (44 points): the ground wing whack's speed over the animation's
    /// time.
    pub wing_whack_curve: [CurvePoint; WING_WHACK_CURVE_POINTS],
}

impl Default for SoloStateTables {
    /// Every word zero: the state of a world that has not loaded the overlays' data (a unit test's
    /// world).
    fn default() -> Self {
        SoloStateTables {
            kazooie_fidgets: [0; 4],
            snooze_crawl_curve: [CurvePoint::default(); 3],
            taxi_drop_sounds: [SoundScriptRef::default(); 3],
            taxi_hover_particles: [0; 36],
            torpedo_rejoin_particles: [0; 29],
            torpedo_boost_particles: [[0; 12]; 3],
            shock_sparks: [0; 13],
            wing_trail: [0; 14],
            wing_whack_curve: [CurvePoint::default(); WING_WHACK_CURVE_POINTS],
        }
    }
}

/// Where the world keeps the solo states' tables.
pub trait SoloStateTablesWorld {
    /// The tables the loader read from the overlays' data.
    fn solo_state_tables(&self) -> &SoloStateTables;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_tables_are_all_zero() {
        let tables = SoloStateTables::default();
        assert_eq!(tables.kazooie_fidgets, [0; 4]);
        assert!(
            tables
                .snooze_crawl_curve
                .iter()
                .all(|p| *p == CurvePoint::default())
        );
        assert!(
            tables
                .wing_whack_curve
                .iter()
                .all(|p| *p == CurvePoint::default())
        );
        assert_eq!(tables.torpedo_boost_particles.len(), 3);
        assert!(
            tables
                .torpedo_boost_particles
                .iter()
                .flatten()
                .all(|word| *word == 0)
        );
    }
}
