//! The stick (`Stick`).
//!
//! Provenance: `core2/bastick.c`, plan `4c/g2/input.md` F11 and F13 (K3, K5, K7). This step
//! (4c K0-a) ports the plain accessors: [`Stick::angle`], [`Stick::distance`], [`Stick::x`],
//! [`Stick::y`], [`Stick::is_frozen`], [`Stick::clockwork_hold`], [`Stick::set_frozen`] and
//! [`Stick::set_zone_max`]. The zone machinery and the update are other steps'.
//!
//! Equivalence decisions:
//! - The two flag setters store the low byte of their `int` (O1).
//! - `bastick_setZoneMax` indexes the five bounds with any `int`; the original writes beside the
//!   array into the block for an index past 4 (no caller passes one), the port panics with a
//!   message of its own (K5, a stop).

/// The stick's block (`BaStick`, +0x128, 0x68 bytes).
#[derive(Default)]
pub struct Stick {
    /// +0x00: the zones pushed by `push_zones` (room for two; the third place is `zones`
    /// itself, a fourth panics: input.md §2, Q-4c2-9).
    pub saved: [StickZones; Stick::SAVED_ROOM],
    pub zones: StickZones, // +0x38
    pub value: [f32; 2],   // +0x54: x, y
    pub angle: f32,        // +0x5C
    pub distance: f32,     // +0x60
    /// +0x64: frozen by the api \[O1: stores its argument\].
    pub frozen: u8,
    /// +0x65: held by the clockwork Kazooie's launch \[O1\].
    pub clockwork_hold: u8,
    /// +0x66: the number of saved zones.
    pub saved_count: u8,
    /// +0x67: set by the reset; the first update reads a resting stick and clears it \[O1\].
    pub fresh: bool,
}
impl Stick {
    pub const SAVED_ROOM: usize = 2;

    /// The stick's angle after the locks.
    #[doc(alias = "bastick_getAngle")]
    pub fn angle(&self) -> f32 {
        self.angle
    }

    /// The stick's distance from the centre, 0 to 1.
    #[doc(alias = "bastick_distance")]
    pub fn distance(&self) -> f32 {
        self.distance
    }

    #[doc(alias = "bastick_getX")]
    pub fn x(&self) -> f32 {
        self.value[0]
    }

    #[doc(alias = "bastick_getY")]
    pub fn y(&self) -> f32 {
        self.value[1]
    }

    /// Freezes the stick (the low byte of the argument).
    #[doc(alias = "bastick_func_8009F18C")]
    pub fn set_frozen(&mut self, frozen: i32) {
        self.frozen = frozen as u8;
    }

    /// Whether the api froze the stick.
    #[doc(alias = "bastick_func_8009F1A4")]
    pub fn is_frozen(&self) -> bool {
        self.frozen != 0
    }

    /// The byte the clockwork Kazooie's launch holds.
    #[doc(alias = "bastick_func_8009EEF8")]
    pub fn clockwork_hold(&self) -> u8 {
        self.clockwork_hold
    }

    /// Sets the five zones' upper ends to the standard bounds (`bastick_resetZones`).
    #[doc(alias = "bastick_resetZones")]
    pub fn reset_zones(&mut self) {
        self.zones.upper = [0.12, 0.2, 0.5, 0.75, 1.0];
    }

    /// Sets the upper end of a zone (0 to 4); panics past the five.
    #[doc(alias = "bastick_setZoneMax")]
    pub fn set_zone_max(&mut self, zone: i32, value: f32) {
        let bound = usize::try_from(zone)
            .ok()
            .and_then(|zone| self.zones.upper.get_mut(zone))
            .unwrap_or_else(|| panic!("bastick_setZoneMax: the zone {zone} is none of 0 to 4"));
        *bound = value;
    }
}

/// The zones' bounds and where the stick is in its zone (`BaStickZone`, 0x1C bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StickZones {
    pub position: f32,   // +0x00
    pub zone: StickZone, // +0x04
    pub upper: [f32; 5], // +0x08: the upper end of each zone
}

/// A zone of the stick (`BsStickZoneId`, 0 to 4) \[O2: closed; the update stores literals\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum StickZone {
    #[default]
    Dead = 0,
    First = 1,
    Second = 2,
    Third = 3,
    Fourth = 4,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stick() -> Stick {
        Stick {
            saved: [StickZones::default(); Stick::SAVED_ROOM],
            zones: StickZones::default(),
            value: [0.25, -0.5],
            angle: 90.0,
            distance: 0.75,
            frozen: 0,
            clockwork_hold: 7,
            saved_count: 0,
            fresh: false,
        }
    }

    #[test]
    fn the_getters_hand_out_their_fields() {
        let stick = stick();
        assert_eq!((stick.x(), stick.y()), (0.25, -0.5));
        assert_eq!((stick.angle(), stick.distance()), (90.0, 0.75));
        assert_eq!(stick.clockwork_hold(), 7);
    }

    #[test]
    fn the_frozen_byte_is_the_low_byte() {
        let mut stick = stick();
        stick.set_frozen(0x100);
        assert!(!stick.is_frozen());
        stick.set_frozen(-1);
        assert!(stick.is_frozen());
    }

    #[test]
    fn a_zone_bound_is_set_by_index() {
        let mut stick = stick();
        stick.set_zone_max(4, 1.0);
        assert_eq!(stick.zones.upper, [0.0, 0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    #[should_panic(expected = "none of 0 to 4")]
    fn a_zone_past_the_fifth_panics() {
        stick().set_zone_max(5, 1.0);
    }
}
