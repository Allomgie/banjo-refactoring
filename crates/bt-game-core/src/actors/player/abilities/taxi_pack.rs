//! The taxi pack (`TaxiPack`) and the passengers' library.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g6/taxi_pack.md` fills it in
//! its own step (nothing is ported here yet).

use bt_core::math::vec3::Vec3;

/// T1. The taxi pack (`D_8012AB70`).
#[derive(Default)]
pub struct TaxiPack {
    pub slots: [TaxiSlot; 16],
}

#[derive(Default)]
pub struct TaxiSlot {
    pub state: TaxiState,
    pub events: TaxiEvents,
    pub passenger: Option<PassengerRef>,
    pub current: TaxiPose,
    pub committed: TaxiPose,
}

/// T2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassengerRef(pub u16);

/// \[O3\]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TaxiEvents(pub i16);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TaxiPose {
    pub position: Vec3,
    pub yaw: f32,
    pub map: i16,
    pub extra: i16,
}

/// \[O2 not closed\]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TaxiState(pub u8);
impl TaxiState {
    pub const FREE: Self = Self(0);
    pub const STORED: Self = Self(1);
    pub const CARRIED: Self = Self(2);
    pub const DROPPED: Self = Self(3);
    pub const DELIVERED: Self = Self(4);
    pub const LANDING: Self = Self(5);
    pub const FLYING: Self = Self(6);
}
