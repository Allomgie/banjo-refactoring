//! The camera settings of the current map: the sway, the pitch range, the
//! roll factor and the zoom (`core2/1E7F3A0.c`).
//!
//! The records ([`MapCameraTables`](super::player_control::MapCameraTables) and
//! [`MapCameraSettings`]) are in [`player_control`](super::player_control), where
//! `g3/player_control.md` declares them. Ported here: the seven getters of the
//! selected entry (F30, `func_800A5B6C` to `func_800A5BCC`) and
//! [`current_map_settings`], which finds the selected entry in
//! [`Cameras`](super::Cameras) (`D_80127100`, `D_8011A1B0`, `D_8011A1BC`).
//!
//! These functions belong to the plan's second part; step
//! `rest_camera_player_control_a` ported them because its
//! [`apply_camera_volume`](super::player_control::apply_camera_volume) reads
//! every one of them (wave 4b: a function calls its own module's functions
//! directly, and the first part cannot be written without them). The map's
//! selection [`select_map_camera_settings`] (`func_800A5AB0`, F29) is step
//! `rest_camera_player_control_b`'s.
//!
//! Equivalence decisions:
//! - The original's getters return the selected entry's fields as the signed or
//!   unsigned bytes they are (`s8` for the sway and the pitch range, `u8` for
//!   the flags), widened to `int`; the port returns them widened the same way.
//! - **The selection.** [`select_map_camera_settings`] stores the index of the
//!   level's list (the last list the table gives the level, none for the default
//!   list) and the index of the current map's entry; the original's pointer into
//!   the list is that pair. The original's loop over the entries ends at the
//!   first entry of the map 0 (the terminator, which carries the defaults), so a
//!   map the list does not name gets the terminator. A list without one is read
//!   on beside the list in the original; the port panics "camera map settings
//!   list without a terminator" (row PC2, glitch candidate). \[D: the map getter
//!   `func_800EA05C` is called with the level, which it does not read.\]
//! - **No entry selected.** The original reads through `D_80127100`, which is
//!   NULL before the first selection. The port's selection is an index into the
//!   tables; an index beyond them panics with "camera map settings not selected"
//!   (DEVIATIONS row PC2, glitch candidate).

use crate::subsystems::camera::CameraState;
use crate::subsystems::camera::player_control::MapCameraSettings;
use crate::world::manager::ManagerWorld;

impl MapCameraSettings {
    /// F30 \[fixed\]. The sway's amount (`s8`).
    #[doc(alias = "func_800A5B6C")]
    pub fn sway_amount(&self) -> i8 {
        self.sway
    }

    /// F30 \[fixed\]. The pitch's range (`s8`, widened).
    #[doc(alias = "func_800A5B7C")]
    pub fn pitch_range_of(&self) -> i32 {
        i32::from(self.pitch_range)
    }

    /// F30 \[fixed\]. The roll's factor.
    #[doc(alias = "func_800A5B8C")]
    pub fn roll(&self) -> f32 {
        self.roll_factor
    }

    /// F30 \[fixed\]. The zoom the map asks for (`u8`, widened; 5 means the far
    /// zoom is not offered).
    #[doc(alias = "func_800A5B9C")]
    pub fn zoom_of(&self) -> i32 {
        i32::from(self.zoom)
    }

    /// F30 \[fixed\]. Whether the C-button turn goes back behind the player each
    /// frame (`u8`, widened).
    #[doc(alias = "func_800A5BAC")]
    pub fn turn_back(&self) -> i32 {
        i32::from(self.auto_turn_back)
    }

    /// F30 \[fixed\]. The pitch's suppression of its slope limit (`u8`, widened).
    #[doc(alias = "func_800A5BBC")]
    pub fn slope(&self) -> i32 {
        i32::from(self.slope_suppressed)
    }

    /// F30 \[fixed\]. The collision's avoidance switch (`u8`, widened).
    #[doc(alias = "func_800A5BCC")]
    pub fn avoidance(&self) -> i32 {
        i32::from(self.avoidance_disabled)
    }
}

/// F29 \[fixed\]. `CameraWorld::select_map_camera_settings` (the world's
/// lifecycle calls it when a map is entered): the current level's list of map
/// settings (the last list the table gives the level, the default list when it
/// gives none) and, in it, the entry of the current map or the list's terminator
/// (the first entry without a map).
///
/// # Panics
///
/// "camera map settings list without a terminator" for a list that ends without
/// one (row PC2).
#[doc(alias = "func_800A5AB0")]
pub fn select_map_camera_settings<W: CameraState + ManagerWorld>(world: &mut W) {
    let level = i32::from(world.current_level().0);
    let list = world
        .cameras()
        .map_settings
        .by_level
        .iter()
        .rposition(|(table_level, _)| *table_level == level);
    let map = i32::from(world.current_map().0);
    let cameras = world.cameras_mut();
    let entries = match list {
        None => &cameras.map_settings.default,
        Some(index) => &cameras.map_settings.by_level[index].1,
    };
    let entry = entries
        .iter()
        .position(|entry| entry.map == 0 || map == i32::from(entry.map))
        .expect("camera map settings list without a terminator");
    cameras.selection.map_list = list;
    cameras.selection.map_entry = entry;
}

/// The settings of the map selected (`Cameras::selection`; the original's
/// `D_80127100`): the entry the selection names in the level's list, or in the
/// default list.
///
/// # Panics
///
/// "camera map settings not selected" when the selection names no entry (row PC2).
pub fn current_map_settings<W: CameraState>(world: &W) -> MapCameraSettings {
    let cameras = world.cameras();
    let list = match cameras.selection.map_list {
        None => Some(&cameras.map_settings.default),
        Some(index) => cameras
            .map_settings
            .by_level
            .get(index)
            .map(|(_, list)| list),
    };
    *list
        .and_then(|list| list.get(cameras.selection.map_entry))
        .expect("camera map settings not selected")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subsystems::camera::Cameras;

    struct Only(Cameras);

    impl CameraState for Only {
        fn cameras(&self) -> &Cameras {
            &self.0
        }
        fn cameras_mut(&mut self) -> &mut Cameras {
            &mut self.0
        }
    }

    fn settings(map: i16) -> MapCameraSettings {
        MapCameraSettings {
            map,
            sway: -3,
            pitch_range: -128,
            roll_factor: 0.5,
            zoom: 255,
            auto_turn_back: 1,
            slope_suppressed: 200,
            avoidance_disabled: 7,
        }
    }

    #[test]
    fn the_getters_widen_the_bytes_as_their_types_say() {
        let entry = settings(1);
        assert_eq!(entry.sway_amount(), -3);
        assert_eq!(entry.pitch_range_of(), -128);
        assert_eq!(entry.roll(), 0.5);
        assert_eq!(entry.zoom_of(), 255);
        assert_eq!(entry.turn_back(), 1);
        assert_eq!(entry.slope(), 200);
        assert_eq!(entry.avoidance(), 7);
    }

    #[test]
    fn the_current_settings_are_the_selected_entry_of_the_default_or_the_levels_list() {
        let mut world = Only(Cameras::default());
        world.0.map_settings.default = vec![settings(1), settings(2)];
        world.0.map_settings.by_level = vec![(9, vec![settings(3)])];
        world.0.selection.map_entry = 1;
        assert_eq!(current_map_settings(&world).map, 2);
        world.0.selection.map_list = Some(0);
        world.0.selection.map_entry = 0;
        assert_eq!(current_map_settings(&world).map, 3);
    }

    #[test]
    #[should_panic(expected = "camera map settings not selected")]
    fn an_entry_beyond_the_list_panics() {
        let mut world = Only(Cameras::default());
        world.0.selection.map_entry = 4;
        current_map_settings(&world);
    }

    #[test]
    #[should_panic(expected = "camera map settings not selected")]
    fn a_list_beyond_the_table_panics() {
        let mut world = Only(Cameras::default());
        world.0.selection.map_list = Some(2);
        current_map_settings(&world);
    }
}
