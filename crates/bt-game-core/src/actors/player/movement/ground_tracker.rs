//! The ground tracker (`GroundTracker`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_ground.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the mode setter, the getters and the setters of the tracker's
//! block (`func_800C5A10`, `func_800C670C`, `func_800C6744`, `func_800C674C`, `func_800C675C`,
//! `func_800C6784`, `func_800C67C8`, `func_800C67D8`, `func_800C67E0`, `func_800C67E8`,
//! `func_800C67F8`, `func_800C6840`, `func_800C68A0`, `func_800C68D4`, `func_800C68DC`,
//! `func_800C68E8`). The free and the defragmentation of the original's heap block
//! (`func_800C5BA4`, `func_800C5BC4`) are dropped (the tracker is a value of the collision block, D-20).
//! The plan's rest adds the other getters and setters (`func_800C6704`, `func_800C673C`,
//! `func_800C6754`, `func_800C67D0`, `func_800C67F0`, `func_800C68AC`, `func_800C68CC`), the choice
//! of the next mode (`func_800C5E14`), the stores of a floor and of water (`func_800C5EB8`,
//! `func_800C5F40`, `func_800C5F8C`, `func_800C5FCC`, `func_800C6038`), the three modes' steps
//! (`func_800C6060`, `func_800C6320`, `func_800C6420`) and the frame's update (`func_800C65E0`).
//! The probes are 4b-2's (`CollisionWorld`): each is one call of the world with its result record.

use crate::actors::framework::world::{AssetRef, EngineWorld};
use crate::actors::player::movement::{MovementDataAccess, MovementWorld};
use crate::subsystems::collision::CollisionWorld;
use crate::subsystems::collision::queries::GroundHit;
use crate::subsystems::collision::queries::copy_triangle;
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use crate::world::spatial::CollisionTriangle;
use crate::world::spatial::{GeometryWorld, SurfaceFlags, TriangleHit};
use bt_core::math::scalar::max_f32;
use bt_core::math::vec3::Vec3;

/// What the tracker's functions ask of the world: the probes and the last hit's vertices and
/// colours (4b-2, 4b-1), the game flags, the frame counter and the movement's ROM content.
pub trait GroundWorld:
    MovementWorld + CollisionWorld + GeometryWorld + ProgressWorld + EngineWorld + MovementDataAccess
{
}
impl<W> GroundWorld for W where
    W: MovementWorld
        + CollisionWorld
        + GeometryWorld
        + ProgressWorld
        + EngineWorld
        + MovementDataAccess
{
}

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

    /// Whether a floor was found this frame (`func_800C6704`).
    #[doc(alias = "func_800C6704")]
    pub fn floor_found(&self) -> bool {
        self.floor_found
    }

    /// How far above the position a floor probe starts (`func_800C673C`).
    #[doc(alias = "func_800C673C")]
    pub fn probe_top(&self) -> f32 {
        self.probe_top
    }

    /// The wading floor byte (`func_800C6754`).
    #[doc(alias = "func_800C6754")]
    pub fn wading_floor(&self) -> u8 {
        self.wading_floor
    }

    /// Whether the water's height is fixed (`func_800C67D0`).
    #[doc(alias = "func_800C67D0")]
    pub fn fixed_water(&self) -> bool {
        self.fixed_water
    }

    /// The floor's triangle record (`func_800C67F0` hands out its address; no caller writes through
    /// it, so the port hands out a copy).
    #[doc(alias = "func_800C67F0")]
    pub fn floor_triangle(&self) -> CollisionTriangle {
        self.floor_triangle
    }

    /// Sets the point the probes start from (`func_800C68AC`; the original copies the caller's
    /// second argument, which its definition omits).
    #[doc(alias = "func_800C68AC")]
    pub fn set_position(&mut self, position: &Vec3) {
        self.position = *position;
    }

    /// Sets the flags the floor probes skip (`func_800C68CC`).
    #[doc(alias = "func_800C68CC")]
    pub fn set_floor_skip(&mut self, skip: SurfaceFlags) {
        self.floor_skip = skip;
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

impl GroundTracker {
    /// The mode the found floor and water ask for: no water, airborne; water but no floor,
    /// swimming; the surface below the player or more than 20 below the floor, airborne; more than
    /// 100 above the floor, swimming; else grounded (`func_800C5E14`).
    #[doc(alias = "func_800C5E14")]
    pub fn next_mode(&self) -> GroundTrackerMode {
        if !self.water_found {
            return GroundTrackerMode::Airborne;
        }
        if !self.floor_found {
            return GroundTrackerMode::Swimming;
        }
        let water = self.water_height;
        if water < self.position.y {
            return GroundTrackerMode::Airborne;
        }
        let depth = water - self.floor_height;
        if depth < -20.0 {
            return GroundTrackerMode::Airborne;
        }
        if depth > 100.0 {
            return GroundTrackerMode::Swimming;
        }
        GroundTrackerMode::Grounded
    }

    /// Stores "no floor": the height of no floor, nothing else of the hit, the given normal
    /// (`func_800C5F8C`, and `func_800C5EB8` without a triangle; the normal is the world's
    /// [`MovementData::no_floor_normal`](crate::actors::player::movement::MovementData)).
    #[doc(alias = "func_800C5F8C")]
    pub fn store_no_floor(&mut self, normal: &Vec3) {
        self.floor_found = true;
        self.floor_flags = SurfaceFlags(0);
        self.floor_reserved = 0;
        self.floor_height = NO_FLOOR_HEIGHT;
        self.floor_owner = None;
        self.floor_normal = *normal;
    }

    /// Stores "no water": the height of no water, nothing else (`func_800C6038`).
    #[doc(alias = "func_800C6038")]
    pub fn store_no_water(&mut self) {
        store_water_fields(self, NO_WATER_HEIGHT, None);
    }
}

/// The floor the fields of a hit describe, with the triangle's vertices and colours when there
/// is one (`func_800C5EB8`): the vertices and colours of the last hit come first, then the copy of
/// the triangle, then the fields.
#[doc(alias = "func_800C5EB8")]
#[allow(clippy::too_many_arguments)]
pub fn store_floor_fields<W: GeometryWorld>(
    world: &mut W,
    tracker: &mut GroundTracker,
    height: f32,
    flags: SurfaceFlags,
    reserved: u16,
    normal: &Vec3,
    owner: Option<AssetRef>,
    triangle: Option<TriangleHit>,
) {
    if let Some(hit) = triangle {
        tracker.floor_vertices = world.last_hit_vertices();
        tracker.floor_colours = world.last_hit_colours();
        tracker.floor_triangle = copy_triangle(&hit.triangle);
    }
    tracker.floor_found = true;
    tracker.floor_flags = flags;
    tracker.floor_reserved = reserved;
    tracker.floor_height = height;
    tracker.floor_owner = owner;
    tracker.floor_normal = *normal;
}

/// Stores a floor hit and its triangle (`func_800C5F40`).
#[doc(alias = "func_800C5F40")]
pub fn store_floor<W: GroundWorld>(
    world: &mut W,
    tracker: &mut GroundTracker,
    hit: &GroundHit,
    triangle: Option<TriangleHit>,
) {
    store_floor_fields(
        world,
        tracker,
        hit.height,
        hit.flags,
        hit.reserved,
        &hit.normal,
        hit.owner,
        triangle,
    );
}

/// The water the tracker stores: its height (the fixed one when the height is fixed), and with a
/// triangle its record and its flags (`func_800C5FCC`).
fn store_water_fields(tracker: &mut GroundTracker, height: f32, triangle: Option<TriangleHit>) {
    let height = if tracker.fixed_water {
        tracker.fixed_water_height
    } else {
        height
    };
    if let Some(hit) = triangle {
        tracker.water_triangle = copy_triangle(&hit.triangle);
        tracker.water_flags = hit.triangle.flags;
    }
    tracker.water_found = true;
    tracker.water_height = height;
}

/// Stores a water hit (`func_800C5FCC`).
#[doc(alias = "func_800C5FCC")]
pub fn store_water<W: GroundWorld>(
    _world: &mut W,
    tracker: &mut GroundTracker,
    height: f32,
    triangle: Option<TriangleHit>,
) {
    store_water_fields(tracker, height, triangle);
}

/// The materials of water: the surface and the water's own bits (`0x20020`).
const WATER_SURFACES: SurfaceFlags = SurfaceFlags::WATER;
/// The part of the water probe's fall that is not looked at (the fall of the last frame counts up
/// to 150).
const LEAST_FALL: f32 = 150.0;

/// The step of an airborne tracker (mode 2): the water below, the floor, and what they say
/// (`func_800C6060`).
#[doc(alias = "func_800C6060")]
pub fn step_airborne<W: GroundWorld>(world: &mut W, tracker: &mut GroundTracker) {
    let position = tracker.position;
    let mut probe_top = tracker.probe_top;
    let mut found_water = false;
    if world.progress_flag(GameFlag::START_UNDERWATER) {
        let fall = max_f32(tracker.previous_position.y - tracker.position.y, LEAST_FALL) + 10.0;
        let (triangle, hit) = world.probe_in_steps(&position, fall, -5.0, tracker.water_skip);
        if triangle.is_some() || tracker.fixed_water {
            store_water(world, tracker, hit.height, triangle);
            found_water = true;
        }
    }
    let (triangle, hit) = world.probe_in_steps(&position, probe_top, -1300.0, tracker.floor_skip);
    let no_floor_normal = world.movement_data().no_floor_normal;
    match triangle {
        None => {
            tracker.store_no_floor(&no_floor_normal);
            if !found_water {
                tracker.store_no_water();
            } else if tracker.position.y < tracker.water_height {
                tracker.set_mode(GroundTrackerMode::Grounded);
            }
        }
        Some(found) if found.triangle.flags.0 & WATER_SURFACES.0 != 0 => {
            store_water(world, tracker, hit.height, triangle);
            if tracker.floor_height < tracker.water_height
                && tracker.position.y < tracker.water_height
            {
                tracker.set_mode(GroundTrackerMode::Grounded);
            }
            let skip = SurfaceFlags(tracker.floor_skip.0 | WATER_SURFACES.0);
            let (triangle, hit) = world.probe_in_steps(&position, probe_top, -450.0, skip);
            match triangle {
                None => tracker.store_no_floor(&no_floor_normal),
                Some(_) if hit.normal.y >= 0.0 => store_floor(world, tracker, &hit, triangle),
                Some(_) => {}
            }
        }
        Some(found)
            if hit.normal.y < 0.0 && found.triangle.flags.0 & SurfaceFlags::TWO_SIDED.0 == 0 =>
        {
            probe_top = hit.height - position.y;
            let skip = SurfaceFlags(tracker.floor_skip.0 | WATER_SURFACES.0);
            let (triangle, hit) =
                world.probe_in_steps(&position, probe_top - 1.0, probe_top - 1300.0, skip);
            if triangle.is_some() {
                store_floor(world, tracker, &hit, triangle);
            } else {
                tracker.store_no_floor(&no_floor_normal);
            }
        }
        Some(_) => {
            store_floor(world, tracker, &hit, triangle);
            if found_water {
                tracker.set_mode(GroundTrackerMode::Grounded);
            } else {
                tracker.store_no_water();
            }
        }
    }
}

/// The step of a grounded or wading tracker (mode 3): the floor again, the water around its last
/// surface, and the mode they ask for (`func_800C6320`).
#[doc(alias = "func_800C6320")]
pub fn step_grounded<W: GroundWorld>(world: &mut W, tracker: &mut GroundTracker) {
    let position = tracker.position;
    let skip = SurfaceFlags(tracker.floor_skip.0 | WATER_SURFACES.0);
    let (triangle, hit) = world.probe_in_steps(&position, tracker.probe_top, -1300.0, skip);
    if triangle.is_some() && hit.normal.y >= 0.0 {
        store_floor(world, tracker, &hit, triangle);
    }
    let water_y = tracker.water_height - position.y;
    let (triangle, hit) = world.probe_in_steps(
        &position,
        water_y + 50.0,
        water_y - 50.0,
        tracker.water_skip,
    );
    if triangle.is_some() || tracker.fixed_water {
        store_water(world, tracker, hit.height, triangle);
    }
    let next = tracker.next_mode();
    if next != GroundTrackerMode::Grounded {
        tracker.set_mode(next);
    }
}

/// How far above the floor a swimming tracker has to be to probe the floor and the water on
/// alternate frames.
const ALTERNATE_ABOVE_FLOOR: f32 = 120.0;

/// The step of a swimming tracker (mode 4): high above the floor the floor and the water are probed
/// on alternate frames (the other keeps its flag of the last frame), a miss right after a hit keeps
/// the water once (`func_800C6420`).
#[doc(alias = "func_800C6420")]
pub fn step_swimming<W: GroundWorld>(world: &mut W, tracker: &mut GroundTracker) {
    let position = tracker.position;
    let above_floor = position.y - tracker.floor_height > ALTERNATE_ABOVE_FLOOR;
    let odd_frame = world.frame_counter().masked(1) != 0;
    if !above_floor || odd_frame {
        if above_floor {
            tracker.water_found = tracker.previous_water_found;
        }
        let skip = SurfaceFlags(tracker.floor_skip.0 | WATER_SURFACES.0);
        let (triangle, hit) = world.probe_in_steps(&position, tracker.probe_top, -390.0, skip);
        if triangle.is_some() {
            if hit.normal.y >= 0.0 {
                store_floor(world, tracker, &hit, triangle);
            }
        } else {
            let normal = world.movement_data().no_floor_normal;
            tracker.store_no_floor(&normal);
        }
    }
    if !above_floor || !odd_frame {
        if above_floor {
            tracker.floor_found = tracker.previous_floor_found;
        }
        let water_y = tracker.water_height - position.y;
        let (triangle, hit) = world.probe_in_steps(
            &position,
            water_y + 140.0,
            water_y - 140.0,
            tracker.water_skip,
        );
        if triangle.is_some() || tracker.fixed_water {
            store_water(world, tracker, hit.height, triangle);
            tracker.keep_water = true;
        } else if tracker.keep_water {
            tracker.keep_water = false;
            tracker.water_found = true;
        }
    }
    let next = tracker.next_mode();
    if next != GroundTrackerMode::Swimming {
        tracker.set_mode(next);
    }
}

/// A frame of the tracker: the found flags move to the previous ones and are cleared; while the
/// search runs (searching mode, or a timer that has not run out, which wraps from 0 to 255) a long
/// probe for water decides between grounded and airborne; then the mode's step; last the position
/// is remembered (`func_800C65E0`).
#[doc(alias = "func_800C65E0")]
pub fn update_ground_tracker<W: GroundWorld>(world: &mut W, tracker: &mut GroundTracker) {
    let state = tracker.mode;
    let mut next = state;
    tracker.previous_floor_found = tracker.floor_found;
    tracker.previous_water_found = tracker.water_found;
    tracker.floor_found = false;
    tracker.water_found = false;
    if state == GroundTrackerMode::Searching || tracker.search_timer != 0 {
        tracker.search_timer = tracker.search_timer.wrapping_sub(1);
        let (triangle, hit) = world.probe(&tracker.position, -100.0, 7000.0, tracker.water_skip);
        if triangle.is_some() {
            store_water(world, tracker, hit.height, triangle);
            tracker.set_mode(GroundTrackerMode::Grounded);
        } else {
            tracker.set_mode(GroundTrackerMode::Airborne);
        }
        next = tracker.mode;
    }
    match next {
        GroundTrackerMode::Airborne => step_airborne(world, tracker),
        GroundTrackerMode::Grounded => step_grounded(world, tracker),
        GroundTrackerMode::Swimming => step_swimming(world, tracker),
        GroundTrackerMode::Unset | GroundTrackerMode::Searching => {}
    }
    tracker.previous_position = tracker.position;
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

    #[test]
    fn the_next_mode_follows_the_found_flags_and_the_depths() {
        let mut t = tracker();
        assert_eq!(t.next_mode(), GroundTrackerMode::Airborne);
        t.water_found = true;
        assert_eq!(t.next_mode(), GroundTrackerMode::Swimming);
        t.floor_found = true;
        t.floor_height = 0.0;
        t.water_height = 50.0;
        assert_eq!(t.next_mode(), GroundTrackerMode::Grounded);
        // The depth 100 is still grounded, above it the player swims.
        t.water_height = 100.0;
        assert_eq!(t.next_mode(), GroundTrackerMode::Grounded);
        t.water_height = 100.5;
        assert_eq!(t.next_mode(), GroundTrackerMode::Swimming);
        // A surface below the player, or more than 20 below the floor, is the air.
        t.water_height = 10.0;
        t.position.y = 10.5;
        assert_eq!(t.next_mode(), GroundTrackerMode::Airborne);
        t.position.y = 10.0;
        t.floor_height = 30.0;
        assert_eq!(t.next_mode(), GroundTrackerMode::Grounded);
        t.floor_height = 30.5;
        assert_eq!(t.next_mode(), GroundTrackerMode::Airborne);
    }

    #[test]
    fn a_fixed_water_height_replaces_the_probed_one() {
        let mut t = tracker();
        t.set_fixed_water(true, 7.0);
        store_water_fields(&mut t, 30.0, None);
        assert_eq!(t.water_height, 7.0);
        assert!(t.water_found);
        t.set_fixed_water(false, 0.0);
        store_water_fields(&mut t, 30.0, None);
        assert_eq!(t.water_height, 30.0);
    }

    #[test]
    fn no_water_stores_the_sentinel() {
        let mut t = tracker();
        t.store_no_water();
        assert_eq!(t.water_height, NO_WATER_HEIGHT);
        assert!(!t.water_found());
    }
}
