//! The camera's underwater state: the tint and the wobble of a camera below
//! the water (`core2/1EEE770.c`, the four functions the mapping gives the
//! camera).
//!
//! The record `g3/controller.md` T5, ROM content that
//! [`Cameras::underwater_tables`](super::Cameras::underwater_tables) holds.
//!
//! Ported here (wave 4b, step K0-camera-b): the lookup of a map's tint entry
//! ([`UnderwaterTables::tint_index`], `func_80114E80`) and the submerged flag
//! ([`underwater_submerged`], `func_801150F0`). `func_801150F8` (the free of
//! the state) is the drop of `Camera::underwater`'s `Option` and
//! `func_80115324` (its defragmentation) is dropped: the heap becomes Rust
//! ownership (D-20). Step K1a (unit `k1a_camera`) ported the creation of the
//! state ([`create_underwater`], `func_80115118`) and its frame
//! ([`update_underwater`], `func_801151C4`). The rest of that plan's functions
//! are ported by the rest of that plan.
//!
//! The state itself is `bt_render`'s [`UnderwaterView`].

use crate::actors::framework::world::UnderwaterWorld;
use crate::subsystems::camera::{CameraRef, CameraState, ViewWorld};
use crate::world::manager::{ManagerWorld, MapId};
use crate::world::scene::SceneWorld;
use crate::world::spatial::{GeometryWorld, SurfaceFlags, TriangleHit};
use bt_core::math::vec3::{self, Vec3};
use bt_render::effects::underwater::UnderwaterView;

// =================================================================== underwater (1EEE770)

/// T5 \[fixed\]. ROM content (`D_80124A50`, `D_80124A58`): the maps of the
/// tint table, and the maps without the effect; loaded by `bt_game` (R-1.10).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UnderwaterTables {
    /// The first byte of each tint entry, up to the terminating 0 entry.
    pub tint_maps: Vec<u8>,
    /// The maps that turn the effect off, up to the terminating 0.
    pub excluded_maps: Vec<i16>,
}

impl UnderwaterTables {
    /// F26 \[fixed\]. The index of the map's tint entry: the first entry whose
    /// map byte equals `map`, else the index of the terminating entry (a map
    /// byte of 0, or the end of the list).
    #[doc(alias = "func_80114E80")]
    pub fn tint_index(&self, map: MapId) -> i32 {
        let mut index = 0;
        for &entry in &self.tint_maps {
            if entry == 0 {
                break;
            }
            if map.0 == u16::from(entry) {
                return index;
            }
            index += 1;
        }
        index
    }
}

/// F27 \[fixed\]. A new underwater state of a camera: the camera, the current
/// map's tint index, not submerged, not wobbled, enabled unless the current map
/// (asked again, as an `s16`) is one of the excluded maps, phase 0. \[The depth
/// is not set: the original's heap block is not cleared and the depth is
/// written before every read (C5); the port starts it at 0.\]
#[doc(alias = "func_80115118")]
pub fn create_underwater<W: CameraState + ManagerWorld>(
    world: &mut W,
    camera: CameraRef,
) -> UnderwaterView {
    let map = world.current_map();
    let table_index = world.cameras().underwater_tables.tint_index(map);
    let map = world.current_map().0 as i16;
    let excluded = world
        .cameras()
        .underwater_tables
        .excluded_maps
        .iter()
        .take_while(|excluded| **excluded != 0)
        .any(|excluded| *excluded == map);
    UnderwaterView {
        camera: i32::from(camera.0),
        table_index,
        depth: 0.0,
        submerged: false,
        wobbled: false,
        enabled: !excluded,
        phase: 0.0,
    }
}

/// How far above the camera a ray for the water surface reaches where the map has
/// no water height at the camera's section.
const LONG_RAY: f32 = 10_000.0;

/// How far above the camera a ray reaches when the section has a water height.
const SHORT_RAY: f32 = 1000.0;

/// Whether a query hit a surface of water (bit 17 of its flags).
fn hit_water(hit: &Option<TriangleHit>) -> bool {
    hit.is_some_and(|hit| hit.triangle.flags.0 & SurfaceFlags::WATER_SURFACE.0 != 0)
}

/// F28 \[fixed\]. A frame of the underwater state of `camera`: from the view's
/// position, a ray up through the map (the material mask, every material),
/// 10,000 long where the camera's section has no water height; with the section's
/// water height ([`SceneWorld::section_value_at`]) a ray of 1,000 whose end is the
/// water height unless the ray hit a surface of water. Without a height the
/// camera is submerged when the ray hit a surface of water; with one when its
/// height is not above the ray's end. When submerged, the depth (the ray's end
/// over the view) is stored and the view wobbles ([`UnderwaterWorld::wobble_underwater`]).
/// \[E: the original takes the state; the camera it belongs to is the state's, so
/// the port finds the state and the view from the camera.\]
///
/// # Panics
///
/// "camera without an underwater state" when the camera has none, and "camera
/// without a controller" when the slot holds none.
#[doc(alias = "func_801151C4")]
pub fn update_underwater<W>(world: &mut W, camera: CameraRef)
where
    W: CameraState + ViewWorld + SceneWorld + GeometryWorld + UnderwaterWorld,
{
    let view = world.cameras().views.slots[usize::from(camera.0)]
        .camera
        .as_ref()
        .expect("camera without a controller")
        .view();
    let position = world.view_position(view);
    let mut water_height = 0.0;
    let mut ray_end = Vec3::default();
    let mut hit_point = Vec3::default();
    let submerged;
    if world.section_value_at(&position, &mut water_height) == 0 {
        vec3::set(&mut ray_end, position.x, position.y + LONG_RAY, position.z);
        let hit = world.map_segment_hit(
            &position,
            &mut ray_end,
            &mut hit_point,
            SurfaceFlags::ALL_MATERIALS,
        );
        submerged =
            hit.is_some_and(|hit| hit.triangle.flags.0 & SurfaceFlags::WATER_SURFACE.0 != 0);
    } else {
        ray_end.x = position.x;
        ray_end.z = position.z;
        ray_end.y = position.y + SHORT_RAY;
        let hit = world.map_segment_hit(
            &position,
            &mut ray_end,
            &mut hit_point,
            SurfaceFlags::ALL_MATERIALS,
        );
        if !hit_water(&hit) {
            ray_end.y = water_height;
        }
        submerged = position.y <= ray_end.y;
    }
    let state = underwater_mut(world, camera);
    state.submerged = submerged;
    if submerged {
        state.depth = ray_end.y - position.y;
        let mut state = *state;
        world.wobble_underwater(&mut state);
        *underwater_mut(world, camera) = state;
    }
}

/// The underwater state of a slot's camera, to change.
///
/// # Panics
///
/// "camera without an underwater state" when the camera has none.
fn underwater_mut<W: CameraState>(world: &mut W, camera: CameraRef) -> &mut UnderwaterView {
    world.cameras_mut().views.slots[usize::from(camera.0)]
        .camera
        .as_mut()
        .and_then(|camera| camera.underwater.as_mut())
        .expect("camera without an underwater state")
}

/// F29 \[fixed\]. The submerged flag (`UnderwaterView::submerged`), read by
/// `Camera::is_submerged`.
#[doc(alias = "func_801150F0")]
pub fn underwater_submerged(view: &UnderwaterView) -> bool {
    view.submerged
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tables(maps: &[u8]) -> UnderwaterTables {
        UnderwaterTables {
            tint_maps: maps.to_vec(),
            excluded_maps: Vec::new(),
        }
    }

    #[test]
    fn a_map_in_the_table_gets_its_index() {
        let table = tables(&[0x10, 0x20, 0x30, 0]);
        assert_eq!(table.tint_index(MapId(0x10)), 0);
        assert_eq!(table.tint_index(MapId(0x30)), 2);
    }

    #[test]
    fn a_map_not_in_the_table_gets_the_terminators_index() {
        let table = tables(&[0x10, 0x20, 0x30, 0]);
        assert_eq!(table.tint_index(MapId(0x40)), 3);
        assert_eq!(
            table.tint_index(MapId(0x110)),
            3,
            "only the low byte is stored"
        );
        assert_eq!(tables(&[0x10, 0x20]).tint_index(MapId(0x40)), 2);
    }

    #[test]
    fn the_search_stops_at_the_first_terminator() {
        let table = tables(&[0x10, 0, 0x30]);
        assert_eq!(table.tint_index(MapId(0x30)), 1);
        assert_eq!(table.tint_index(MapId(0)), 1);
    }

    #[test]
    fn the_flag_is_the_views_submerged_flag() {
        let mut view = UnderwaterView::default();
        assert!(!underwater_submerged(&view));
        view.submerged = true;
        assert!(underwater_submerged(&view));
    }
}
