//! The snowball's modules (Hailfire Peaks' transformation 2, state class 22).
//!
//! The snowball's health is its size: rolling on snow grows it by one level per 1000 units
//! rolled, a hot map melts it by one level per 7.5 seconds and the last level melts it away. Each
//! level has a scale, a collision size and the camera's zoom scales (tables of the overlay, read
//! through the world by symbol); the change between two levels is a one-second transition with
//! the wobble and a grow or shrink sound. Holding B boosts. The model rolls: a roll angle on one
//! bone drives the animation timer; when the ball stops, the angle completes its turn and settles
//! at 0.
//!
//! [`SnowballForm`] is wave 4d's block (+0x110 of the player); [`component`] holds the block's
//! functions (`ba/snowll.c`, overlay `basnowball`), [`states`] the nine states and the family's
//! session (`bs/snowball.c`, overlay `bssnowball`).

pub mod component;
pub mod states;

/// T6. +0x110 (0x30 bytes, `ba/snowll.c`): the snowball. Owner: group T1 (the fields are
/// T1's names, P2-122). 4c reads `scale` (through `TransformationsWorld::snowball_scale`).
///
/// The three mode bytes stay raw (G1): [`SnowballRollState::of`], [`SnowballSizeMode::of`] and
/// [`SnowballBoostMode::of`] read them, a byte outside the enum runs no arm.
#[derive(Clone, Debug, Default, PartialEq)]
#[doc(alias = "basnowball_entrypoint_0")]
pub struct SnowballForm {
    /// +0x00: the distance rolled on snow since the last growth.
    pub rolled_distance: f32,
    /// +0x04: the seconds until the next melt.
    pub melt_timer: f32,
    /// +0x08: the roll angle (degrees).
    pub roll_angle: f32,
    /// +0x0C: the rolling speed the angle follows.
    pub roll_speed: f32,
    /// +0x10: the speed the angle settles with (a floor of 300 on the rolling speed).
    pub settle_speed: f32,
    /// +0x14: the roll state ([`SnowballRollState`]; 0 is "none yet").
    pub roll_state: u8,
    /// +0x18: the size transition's time (1 down to 0).
    pub size_time: f32,
    /// +0x1C: the size factor (`_basnowball_entrypoint_4`).
    pub scale: f32,
    /// +0x20: the scale a transition starts from.
    pub from_scale: f32,
    /// +0x24: the scale a transition ends in.
    pub to_scale: f32,
    /// +0x28: the size mode ([`SnowballSizeMode`]; 0 is "none yet").
    pub size_mode: u8,
    /// +0x2C \[O1\]: the boost is requested.
    pub boost_requested: bool,
    /// +0x2D: the boost mode ([`SnowballBoostMode`]).
    pub boost_mode: u8,
}

/// T2 \[G1\]. The roll state (+0x14): the angle follows the speed, or it settles to 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnowballRollState {
    /// 1: the angle follows the rolling speed.
    Rolling = 1,
    /// 2: the angle completes its turn and stops at 0.
    Settling = 2,
}

impl SnowballRollState {
    /// The state of a byte (`None` for 0, the state before the first, and beyond 2).
    pub fn of(byte: u8) -> Option<Self> {
        match byte {
            1 => Some(Self::Rolling),
            2 => Some(Self::Settling),
            _ => None,
        }
    }
}

/// T2 \[G1\]. The size mode (+0x28): steady at the level's scale, or in a transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnowballSizeMode {
    /// 1: the scale is the level's.
    Steady = 1,
    /// 2: the scale moves to the new level's over a second.
    Changing = 2,
}

impl SnowballSizeMode {
    /// The mode of a byte (`None` for 0, the mode before the first, and beyond 2).
    pub fn of(byte: u8) -> Option<Self> {
        match byte {
            1 => Some(Self::Steady),
            2 => Some(Self::Changing),
            _ => None,
        }
    }
}

/// T2 \[G1\]. The boost mode (+0x2D).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnowballBoostMode {
    /// 0: before the form is entered.
    Off = 0,
    /// 1: no boost.
    Cruising = 1,
    /// 2: boosting (the flag 0x3C is set, the track plays).
    Boosting = 2,
}

impl SnowballBoostMode {
    /// The mode of a byte (`None` beyond 2).
    pub fn of(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Off),
            1 => Some(Self::Cruising),
            2 => Some(Self::Boosting),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SnowballBoostMode, SnowballRollState, SnowballSizeMode};

    #[test]
    fn the_roll_states_are_one_and_two() {
        assert_eq!(SnowballRollState::of(0), None);
        assert_eq!(SnowballRollState::of(1), Some(SnowballRollState::Rolling));
        assert_eq!(SnowballRollState::of(2), Some(SnowballRollState::Settling));
        assert_eq!(SnowballRollState::of(3), None);
        assert_eq!(SnowballRollState::Rolling as u8, 1);
        assert_eq!(SnowballRollState::Settling as u8, 2);
    }

    #[test]
    fn the_size_modes_are_one_and_two() {
        assert_eq!(SnowballSizeMode::of(0), None);
        assert_eq!(SnowballSizeMode::of(1), Some(SnowballSizeMode::Steady));
        assert_eq!(SnowballSizeMode::of(2), Some(SnowballSizeMode::Changing));
        assert_eq!(SnowballSizeMode::of(3), None);
        assert_eq!(SnowballSizeMode::Steady as u8, 1);
        assert_eq!(SnowballSizeMode::Changing as u8, 2);
    }

    #[test]
    fn the_boost_modes_are_zero_to_two() {
        assert_eq!(SnowballBoostMode::of(0), Some(SnowballBoostMode::Off));
        assert_eq!(SnowballBoostMode::of(1), Some(SnowballBoostMode::Cruising));
        assert_eq!(SnowballBoostMode::of(2), Some(SnowballBoostMode::Boosting));
        assert_eq!(SnowballBoostMode::of(3), None);
        assert_eq!(SnowballBoostMode::Off as u8, 0);
        assert_eq!(SnowballBoostMode::Cruising as u8, 1);
        assert_eq!(SnowballBoostMode::Boosting as u8, 2);
    }
}
