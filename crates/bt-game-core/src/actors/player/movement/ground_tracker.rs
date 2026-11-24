//! The ground tracker (`GroundTracker`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/movement_ground.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::framework::world::AssetRef;
use crate::world::spatial::CollisionTriangle;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::vec3::Vec3;

/// T1. The ground tracker (`GroundState`, 0xA0 bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum GroundTrackerMode {
    Unset = 0,
    Searching = 1,
    Airborne = 2,
    Grounded = 3,
    Swimming = 4,
}
