//! The stick (`Stick`).
//!
//! Provenance: `core2/bastick.c`, plan `4c/g2/input.md` F10 to F13a (K1 to K8). Step 4c K0-a
//! ported the plain accessors: [`Stick::angle`], [`Stick::distance`], [`Stick::x`],
//! [`Stick::y`], [`Stick::is_frozen`], [`Stick::clockwork_hold`], [`Stick::set_frozen`],
//! [`Stick::reset_zones`] and [`Stick::set_zone_max`]. Wave 4c's rest adds [`Stick::reset`],
//! [`update_stick`] (with the private zone update and [`position_in_zone`]),
//! [`Stick::zone`], [`Stick::zone_position`], [`Stick::set_three_zones`],
//! [`Stick::set_three_zones_wide`], [`Stick::push_zones`], [`Stick::pop_zones`],
//! [`Stick::set_clockwork_hold`] and [`stick_angle_in_view`].
//!
//! Equivalence decisions:
//! - The two flag setters store the low byte of their `int` (O1).
//! - `bastick_setZoneMax` indexes the five bounds with any `int`; the original writes beside the
//!   array into the block for an index past 4 (no caller passes one), the port panics with a
//!   message of its own (K5, a stop).
//! - The stack of saved zones holds two places beside the block's own zones (the third place is
//!   the zones themselves, a fourth lies beyond the block). The third push therefore copies the
//!   zones onto themselves, as the original's copy does; the fourth push, and a pop that would
//!   read the place 3 or beyond, panic with a message of their own (K6, Q-4c2-9: glitch
//!   candidates; no caller reaches them). A pop at count 0 wraps the count to 255 in the original
//!   and reads far beyond the block: it panics here before it changes anything.
//! - The zone update is a chain without an else: a distance that matches no bound (NaN) keeps
//!   the zone and its position (K4). The position in a zone is `(distance - lower) / (upper -
//!   lower)` in `f32`, in this order.
//! - The copy of a zone block (`__bastick_zoneCopy`, `aligned4_memcpy` of 28 bytes) is a `Copy`
//!   assignment (merged).
//! - The player's position, which `bastick_getAngleRelativeToBanjo` asks first and drops, is
//!   asked through [`StickViewWorld`] all the same (the original's call is observable); the
//!   original hands its player's view to the heading without a test, a player without a view
//!   panics here (glitch candidate).

use crate::actors::player::{ControlMask, PlayerSlot, PlayersState};
use bt_core::math::trig::atan2_degrees_with_hypot;
use bt_render::gfx::split_screen::ViewHandle;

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
    #[doc(alias = "func_800F5CC0")]
    pub fn angle(&self) -> f32 {
        self.angle
    }

    /// The stick's distance from the centre, 0 to 1.
    #[doc(alias = "bastick_distance")]
    #[doc(alias = "func_800F5CEC")]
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

    /// The stick's block of a new player (`bastick_reset`): everything 0, fresh, no saved zones,
    /// the zone `Dead` and the standard bounds ([`Stick::reset_zones`]). The saved places keep
    /// what they hold.
    #[doc(alias = "bastick_reset")]
    pub fn reset(&mut self) {
        self.frozen = 0;
        self.clockwork_hold = 0;
        self.zones.position = 0.0;
        self.angle = 0.0;
        self.distance = 0.0;
        self.value = [0.0, 0.0];
        self.fresh = true;
        self.zones.zone = StickZone::Dead;
        self.saved_count = 0;
        self.reset_zones();
    }

    /// The zone the stick is in.
    #[doc(alias = "bastick_getZone")]
    pub fn zone(&self) -> StickZone {
        self.zones.zone
    }

    /// How far the stick is through its zone, 0 to 1.
    #[doc(alias = "bastick_getZonePosition")]
    pub fn zone_position(&self) -> f32 {
        self.zones.position
    }

    /// Sets the clockwork Kazooie's hold (the low byte of the argument).
    #[doc(alias = "bastick_func_8009F198")]
    pub fn set_clockwork_hold(&mut self, hold: i32) {
        self.clockwork_hold = hold as u8;
    }

    /// The three-zone layout of the states: the bounds 0.12, 0.5 and 1.0 for the zones 0 to 2.
    #[doc(alias = "bastick_func_8009F258")]
    pub fn set_three_zones(&mut self) {
        self.zones.upper[0] = 0.12;
        self.zones.upper[1] = 0.5;
        self.zones.upper[2] = 1.0;
    }

    /// The three-zone layout with the wide second zone: the bounds 0.12, 0.6 and 1.0.
    #[doc(alias = "bastick_func_8009F2A4")]
    pub fn set_three_zones_wide(&mut self) {
        self.zones.upper[0] = 0.12;
        self.zones.upper[1] = 0.6;
        self.zones.upper[2] = 1.0;
    }

    /// Saves the zones (`bastick_pushZone`): they go to the place the count names, the count
    /// grows by one (a byte).
    ///
    /// # Panics
    ///
    /// "bastick_pushZone: the saved place {n} lies beyond the block" at count 3 or more (the
    /// original writes over the block's own words; glitch candidate, K6).
    #[doc(alias = "bastick_pushZone")]
    #[doc(alias = "__bastick_zoneCopy")]
    pub fn push_zones(&mut self) {
        let place = usize::from(self.saved_count);
        match place {
            0..=1 => self.saved[place] = self.zones,
            // The third place is the zones themselves: the copy changes nothing.
            2 => {}
            beyond => panic!("bastick_pushZone: the saved place {beyond} lies beyond the block"),
        }
        self.saved_count = self.saved_count.wrapping_add(1);
    }

    /// Takes the zones back (`bastick_popZone`): the count shrinks by one (a byte), then the
    /// place it names is copied over the zones.
    ///
    /// # Panics
    ///
    /// "bastick_popZone: nothing is saved" at count 0 (the original's count wraps to 255 and
    /// reads far beyond the block), "bastick_popZone: the saved place {n} lies beyond the block"
    /// for a count above 3 (glitch candidates, K6).
    #[doc(alias = "bastick_popZone")]
    #[doc(alias = "__bastick_zoneCopy")]
    pub fn pop_zones(&mut self) {
        let place = self
            .saved_count
            .checked_sub(1)
            .unwrap_or_else(|| panic!("bastick_popZone: nothing is saved"));
        self.saved_count = place;
        match usize::from(place) {
            index @ 0..=1 => self.zones = self.saved[index],
            // The third place is the zones themselves: the copy changes nothing.
            2 => {}
            beyond => panic!("bastick_popZone: the saved place {beyond} lies beyond the block"),
        }
    }

    /// Sorts the distance into its zone (`bastick_updateZone`): the first zone whose bounds
    /// hold; no match (a NaN distance) keeps the zone and its position.
    #[doc(alias = "bastick_updateZone")]
    pub fn update_zone(&mut self) {
        let distance = self.distance;
        let upper = self.zones.upper;
        if distance <= upper[0] {
            self.zones.zone = StickZone::Dead;
            self.zones.position = 0.0;
            return;
        }
        const ZONES: [StickZone; 4] = [
            StickZone::First,
            StickZone::Second,
            StickZone::Third,
            StickZone::Fourth,
        ];
        for (index, zone) in ZONES.into_iter().enumerate() {
            let (lower, upper) = (upper[index], upper[index + 1]);
            if lower < distance && distance <= upper {
                self.zones.zone = zone;
                self.zones.position = position_in_zone(distance, lower, upper);
                return;
            }
        }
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

/// How far `distance` is through the zone from `lower` to `upper` (`bastick_calculateZonePosition`):
/// `(distance - lower) / (upper - lower)`.
#[doc(alias = "bastick_calculateZonePosition")]
pub fn position_in_zone(distance: f32, lower: f32, upper: f32) -> f32 {
    (distance - lower) / (upper - lower)
}

/// One frame of the stick of a player (`bastick_update`): the buttons' history hands over the
/// stick; the stick reads as resting while the api froze it, the clockwork Kazooie holds it, the
/// block is fresh (that clears `fresh`) or the control mask has no R-tap bit (that clears it too);
/// the distance is the length of the vector, the angle is asked only for a distance that is not 0,
/// the distance is clamped to 1.0 after the angle, then the zone is sorted.
///
/// # Panics
///
/// As [`crate::actors::player::state_machine::control_mask::ControlMaskStack::allows`] (the mask
/// is asked only when no earlier test cuts it off), and as [`atan2_degrees_with_hypot`].
#[doc(alias = "bastick_update")]
pub fn update_stick<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let player = world.player_mut(player);
    let stick = &mut player.stick;
    stick.value = player.buttons.stick();
    if stick.frozen != 0
        || stick.clockwork_hold != 0
        || stick.fresh
        || !player.control_mask.allows(ControlMask::R_TAPS)
    {
        stick.fresh = false;
        stick.value = [0.0, 0.0];
    }
    let [x, y] = stick.value;
    stick.distance = (y * y + x * x).sqrt();
    if stick.distance != 0.0 {
        stick.angle = atan2_degrees_with_hypot(y, x, stick.distance);
    }
    if 1.0 < stick.distance {
        stick.distance = 1.0;
    }
    stick.update_zone();
}

/// The stick's angle turned by the view of the player's camera (`bastick_getAngleRelativeToBanjo`):
/// the player's position is asked and dropped, then the heading of the player's view for the
/// stick's angle.
///
/// # Panics
///
/// "stick_angle_in_view: the player has no view" for a player without one (the original hands the
/// null view on; glitch candidate).
#[doc(alias = "bastick_getAngleRelativeToBanjo")]
pub fn stick_angle_in_view<W: PlayersState + StickViewWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> f32 {
    world.ask_position(player);
    let view = world
        .player_view_of(player)
        .expect("stick_angle_in_view: the player has no view");
    let angle = world.player(player).stick.angle;
    world.view_heading(view, angle)
}

/// What the stick's view angle asks of the world, one method per original callee (R-lower, form
/// 2): narrow on purpose, the owners are `movement`, `camera::player_control` and
/// `bt_render::camera::view`.
pub trait StickViewWorld {
    /// `func_8009C128`. Where the player is; the original asks and drops the answer.
    fn ask_position(&mut self, player: PlayerSlot);
    /// `func_800A4C48`. The player's view (`subsystems::camera::player_control::player_view`);
    /// `None` for a player without one.
    fn player_view_of(&mut self, player: PlayerSlot) -> Option<ViewHandle>;
    /// `func_800CAF00`. The view's yaw plus the offset plus a quarter turn, in 0 to 360 degrees
    /// (`bt_render::camera::view::View::heading`).
    fn view_heading(&mut self, view: ViewHandle, offset: f32) -> f32;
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

    #[test]
    fn a_reset_stick_is_fresh_and_dead_with_the_standard_bounds() {
        let mut stick = stick();
        stick.frozen = 1;
        stick.saved_count = 2;
        stick.zones.zone = StickZone::Third;
        stick.zones.position = 0.5;
        stick.reset();
        assert!(stick.fresh && !stick.is_frozen());
        assert_eq!(
            (stick.x(), stick.y(), stick.angle(), stick.distance()),
            (0.0, 0.0, 0.0, 0.0)
        );
        assert_eq!(
            (stick.zone(), stick.zone_position(), stick.saved_count),
            (StickZone::Dead, 0.0, 0)
        );
        assert_eq!(stick.zones.upper, [0.12, 0.2, 0.5, 0.75, 1.0]);
    }

    #[test]
    fn the_zone_follows_the_distance_and_a_nan_keeps_it() {
        let mut stick = stick();
        stick.reset_zones();
        for (distance, zone, position) in [
            (0.0, StickZone::Dead, 0.0),
            (0.12, StickZone::Dead, 0.0),
            (0.16, StickZone::First, (0.16f32 - 0.12) / (0.2f32 - 0.12)),
            (0.5, StickZone::Second, 1.0),
            (1.0, StickZone::Fourth, 1.0),
        ] {
            stick.distance = distance;
            stick.update_zone();
            assert_eq!(
                (stick.zone(), stick.zone_position()),
                (zone, position),
                "{distance}"
            );
        }
        stick.distance = f32::NAN;
        stick.update_zone();
        assert_eq!(
            (stick.zone(), stick.zone_position()),
            (StickZone::Fourth, 1.0)
        );
        // Beyond the last bound no zone matches either.
        stick.distance = 1.5;
        stick.update_zone();
        assert_eq!(stick.zone(), StickZone::Fourth);
    }

    #[test]
    fn the_three_zone_layouts_set_the_first_three_bounds() {
        let mut stick = stick();
        stick.reset_zones();
        stick.set_three_zones();
        assert_eq!(stick.zones.upper, [0.12, 0.5, 1.0, 0.75, 1.0]);
        stick.set_three_zones_wide();
        assert_eq!(stick.zones.upper, [0.12, 0.6, 1.0, 0.75, 1.0]);
    }

    #[test]
    fn pushed_zones_come_back_and_the_third_place_is_the_zones_themselves() {
        let mut stick = stick();
        stick.reset_zones();
        stick.push_zones();
        stick.set_zone_max(0, 0.3);
        stick.push_zones();
        stick.set_zone_max(0, 0.4);
        // Count 2: the copy lands on the zones themselves.
        stick.push_zones();
        assert_eq!((stick.saved_count, stick.zones.upper[0]), (3, 0.4));
        stick.pop_zones();
        assert_eq!((stick.saved_count, stick.zones.upper[0]), (2, 0.4));
        stick.pop_zones();
        assert_eq!((stick.saved_count, stick.zones.upper[0]), (1, 0.3));
        stick.pop_zones();
        assert_eq!((stick.saved_count, stick.zones.upper[0]), (0, 0.12));
    }

    #[test]
    #[should_panic(expected = "bastick_pushZone: the saved place 3 lies beyond the block")]
    fn a_fourth_push_panics() {
        let mut stick = stick();
        stick.saved_count = 3;
        stick.push_zones();
    }

    #[test]
    #[should_panic(expected = "bastick_popZone: nothing is saved")]
    fn a_pop_at_count_zero_panics() {
        stick().pop_zones();
    }

    #[test]
    #[should_panic(expected = "bastick_popZone: the saved place 3 lies beyond the block")]
    fn a_pop_from_count_four_panics() {
        let mut stick = stick();
        stick.saved_count = 4;
        stick.pop_zones();
    }

    #[test]
    fn the_clockwork_hold_is_the_low_byte() {
        let mut stick = stick();
        stick.set_clockwork_hold(0x1FF);
        assert_eq!(stick.clockwork_hold(), 0xFF);
    }

    #[test]
    fn the_position_in_a_zone_is_the_fraction_of_its_width() {
        assert_eq!(
            position_in_zone(0.15, 0.1, 0.2),
            (0.15f32 - 0.1) / (0.2f32 - 0.1)
        );
    }
}
