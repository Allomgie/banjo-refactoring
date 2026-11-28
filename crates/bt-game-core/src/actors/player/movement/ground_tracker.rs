//! The ground tracker (`GroundTracker`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_ground.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the mode setter, the getters and the setters of the tracker's
//! block (`func_800C5A10`, `func_800C670C`, `func_800C6744`, `func_800C674C`, `func_800C675C`,
//! `func_800C6784`, `func_800C67C8`, `func_800C67D8`, `func_800C67E0`, `func_800C67E8`,
//! `func_800C67F8`, `func_800C6840`, `func_800C68A0`, `func_800C68D4`, `func_800C68DC`,
//! `func_800C68E8`). The free and the defragmentation of the original's heap block
//! (`func_800C5BA4`, `func_800C5BC4`) are dropped (the tracker is a value of the collision block, D-20);
//! the update and the probes are the plan's rest.

use crate::actors::framework::world::AssetRef;
use crate::world::spatial::CollisionTriangle;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::vec3::Vec3;

/// T1. The ground tracker (`GroundState`, 0xA0 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct GroundTracker {
    pub floor_owner: Option<AssetRef>,
    pub floor_triangle: CollisionTriangle,
    pub water_triangle: CollisionTriangle,
    pub floor_vertices: [Vec3; 3],
    pub floor_colours: [[u8; 4]; 3],
    pub position: Vec3,
    pub previous_position: Vec3,
    pub floor_normal: Vec3,
    pub floor_height: f32,
    pub water_height: f32,
    pub probe_top: f32,
    pub floor_flags: SurfaceFlags,
    pub water_flags: SurfaceFlags,
    pub floor_skip: SurfaceFlags,
    pub water_skip: SurfaceFlags,
    pub floor_reserved: u16,
    pub floor_found: bool,
    pub water_found: bool,
    pub previous_floor_found: bool,
    pub previous_water_found: bool,
    pub keep_water: bool,
    pub search_timer: u8,
    pub mode: GroundTrackerMode,
    pub wading_floor: u8,
    pub fixed_water_height: f32,
    pub fixed_water: bool,
}

/// T1 \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum GroundTrackerMode {
    #[default]
    Unset = 0,
    Searching = 1,
    Airborne = 2,
    Grounded = 3,
    Swimming = 4,
}

/// The floor height of a tracker that has found no floor.
pub const NO_FLOOR_HEIGHT: f32 = -18000.0;

impl GroundTracker {
    /// A tracker as the collision block's init makes it: nothing found (no floor, no water, the
    /// up-facing normal), the probe from 100 above, the water filter on every material, the mode
    /// searching (`func_800C5A38`; the allocation is dropped, the tracker is owned).
    #[doc(alias = "func_800C5A38")]
    pub fn new() -> Self {
        let mut tracker = Self {
            floor_colours: [[255; 4]; 3],
            floor_normal: Vec3::new(0.0, 1.0, 0.0),
            floor_height: NO_FLOOR_HEIGHT,
            water_height: NO_WATER_HEIGHT,
            probe_top: 100.0,
            water_skip: SurfaceFlags::ALL_MATERIALS,
            ..Self::default()
        };
        tracker.set_mode(GroundTrackerMode::Searching);
        tracker
    }

    /// Restarts the search: the mode is searching again (`func_800C5B84`).
    #[doc(alias = "func_800C5B84")]
    pub fn restart(&mut self) {
        self.set_mode(GroundTrackerMode::Searching);
    }

    /// Switches the mode: searching starts the search timer at 5, swimming keeps the water for one
    /// miss; then the mode is stored (`func_800C5A10`; every caller passes a literal 1 to 4 or the next
    /// mode).
    #[doc(alias = "func_800C5A10")]
    pub fn set_mode(&mut self, mode: GroundTrackerMode) {
        if mode == GroundTrackerMode::Searching {
            self.search_timer = 5;
        }
        if mode == GroundTrackerMode::Swimming {
            self.keep_water = true;
        }
        self.mode = mode;
    }

    /// Whether water was found, but never when the water height is the "no water" value
    /// (`func_800C670C`; the one test of the sentinel).
    #[doc(alias = "func_800C670C")]
    pub fn water_found(&self) -> bool {
        if NO_WATER_HEIGHT == self.water_height {
            return false;
        }
        self.water_found
    }

    /// The flags of the floor's triangle (`func_800C6744`).
    #[doc(alias = "func_800C6744")]
    pub fn floor_flags(&self) -> SurfaceFlags {
        self.floor_flags
    }

    /// The reserved halfword of the floor hit (`func_800C674C`).
    #[doc(alias = "func_800C674C")]
    pub fn floor_reserved(&self) -> u16 {
        self.floor_reserved
    }

    /// The floor's normal (`func_800C675C`).
    #[doc(alias = "func_800C675C")]
    pub fn floor_normal(&self) -> Vec3 {
        self.floor_normal
    }

    /// The height of the floor; with a wading floor set it is at least 15 below the water surface
    /// (`func_800C6784`).
    #[doc(alias = "func_800C6784")]
    pub fn floor_height(&self) -> f32 {
        if self.wading_floor != 0 {
            let limit = self.water_height - 15.0;
            if self.floor_height < limit {
                return limit;
            }
        }
        self.floor_height
    }

    /// The owner of the floor hit (`func_800C67C8`).
    #[doc(alias = "func_800C67C8")]
    pub fn floor_owner(&self) -> Option<AssetRef> {
        self.floor_owner
    }

    /// The height of the water surface (`func_800C67D8`).
    #[doc(alias = "func_800C67D8")]
    pub fn water_height(&self) -> f32 {
        self.water_height
    }

    /// The flags of the water's triangle (`func_800C67E0`).
    #[doc(alias = "func_800C67E0")]
    pub fn water_flags(&self) -> SurfaceFlags {
        self.water_flags
    }

    /// The water's triangle record (`func_800C67E8` hands out its address; no caller writes through
    /// it, so the port hands out a copy).
    #[doc(alias = "func_800C67E8")]
    pub fn water_triangle(&self) -> CollisionTriangle {
        self.water_triangle
    }

    /// The colours of the floor triangle's three vertices (`func_800C67F8`).
    #[doc(alias = "func_800C67F8")]
    pub fn floor_colours(&self) -> [[u8; 4]; 3] {
        self.floor_colours
    }

    /// The floor triangle's three vertices (`func_800C6840`).
    #[doc(alias = "func_800C6840")]
    pub fn floor_vertices(&self) -> [Vec3; 3] {
        self.floor_vertices
    }

    /// How far above the position a floor probe starts (`func_800C68A0`).
    #[doc(alias = "func_800C68A0")]
    pub fn set_probe_top(&mut self, height: f32) {
        self.probe_top = height;
    }

    /// Sets the wading floor byte as it comes (`func_800C68D4`).
    #[doc(alias = "func_800C68D4")]
    pub fn set_wading_floor(&mut self, value: u8) {
        self.wading_floor = value;
    }

    /// Starts the search again at the next update (`func_800C68DC`).
    #[doc(alias = "func_800C68DC")]
    pub fn search_again(&mut self) {
        self.search_timer = 1;
    }

    /// Switches the fixed water height on or off (`func_800C68E8`): switching it off while it was on
    /// restarts the search; the height is stored only when it is switched on.
    #[doc(alias = "func_800C68E8")]
    pub fn set_fixed_water(&mut self, enabled: bool, height: f32) {
        if self.fixed_water && !enabled {
            self.search_timer = 1;
        }
        if enabled {
            self.fixed_water_height = height;
        }
        self.fixed_water = enabled;
    }
}

/// The height the tracker holds when no water was found (a code literal of the original).
pub const NO_WATER_HEIGHT: f32 = -19000.0;

#[cfg(test)]
mod tests {
    use super::*;

    fn tracker() -> GroundTracker {
        GroundTracker {
            floor_owner: None,
            floor_triangle: CollisionTriangle::default(),
            water_triangle: CollisionTriangle::default(),
            floor_vertices: [Vec3::ZERO; 3],
            floor_colours: [[0; 4]; 3],
            position: Vec3::ZERO,
            previous_position: Vec3::ZERO,
            floor_normal: Vec3::ZERO,
            floor_height: 0.0,
            water_height: 0.0,
            probe_top: 0.0,
            floor_flags: SurfaceFlags::default(),
            water_flags: SurfaceFlags::default(),
            floor_skip: SurfaceFlags::default(),
            water_skip: SurfaceFlags::default(),
            floor_reserved: 0,
            floor_found: false,
            water_found: false,
            previous_floor_found: false,
            previous_water_found: false,
            keep_water: false,
            search_timer: 0,
            mode: GroundTrackerMode::Unset,
            wading_floor: 0,
            fixed_water_height: 0.0,
            fixed_water: false,
        }
    }

    #[test]
    fn the_modes_side_effects() {
        let mut t = tracker();
        t.set_mode(GroundTrackerMode::Searching);
        assert_eq!((t.search_timer, t.keep_water), (5, false));
        t.set_mode(GroundTrackerMode::Swimming);
        assert_eq!((t.search_timer, t.keep_water), (5, true));
        t.set_mode(GroundTrackerMode::Grounded);
        assert_eq!(t.mode, GroundTrackerMode::Grounded);
    }

    #[test]
    fn the_wading_floor_is_raised_to_fifteen_below_the_water() {
        let mut t = tracker();
        t.water_height = 100.0;
        t.floor_height = 10.0;
        assert_eq!(t.floor_height(), 10.0);
        t.wading_floor = 1;
        assert_eq!(t.floor_height(), 85.0);
        t.floor_height = 90.0;
        assert_eq!(t.floor_height(), 90.0);
    }

    #[test]
    fn the_water_found_flag_is_hidden_without_water() {
        let mut t = tracker();
        t.water_found = true;
        t.water_height = 5.0;
        assert!(t.water_found());
        t.water_height = NO_WATER_HEIGHT;
        assert!(!t.water_found());
    }

    #[test]
    fn switching_the_fixed_water_off_restarts_the_search() {
        let mut t = tracker();
        t.set_fixed_water(true, 12.0);
        assert!(t.fixed_water);
        assert_eq!((t.fixed_water_height, t.search_timer), (12.0, 0));
        t.set_fixed_water(false, 99.0);
        assert!(!t.fixed_water);
        assert_eq!((t.fixed_water_height, t.search_timer), (12.0, 1));
    }
}
