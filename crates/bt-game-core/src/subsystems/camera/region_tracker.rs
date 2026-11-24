//! The region tracker of a player: which region of the zone bounds the player
//! is in and whether the camera follows it (`core2/1E6A480.c`).
//!
//! The record is step K0-D's (`g3/player_control.md` F4's block, INTERFACE 3.3);
//! step `rest_camera_player_control_a` (wave 4b) ports the file's functions:
//! [`reset_region_tracker`] (`func_80090B98`), [`set_region_set_enabled`]
//! (`func_80090C00`), [`RegionTracker::set_always_follow`] (`func_80090C28`),
//! [`update_region_tracker`] (`func_80090C34`) and, which no unit's list had,
//! the two readers [`RegionTracker::region_set`] (`func_80090E24`) and
//! [`RegionTracker::found_last_frame()`] (`func_80090E30`). The size function
//! `func_80090B90` is dropped (the block is a typed field, D-20).
//!
//! The block is Player +0x2C: a function that reads or writes it takes the
//! player's slot and the block (4c copies the blocks out and back, `g3/player_control.md`
//! section 3).
//!
//! Equivalence decisions:
//! - **The decomp's second copy of `func_80090C34`** (under `NONMATCHING`) is a
//!   stub of the same function; the port follows the full one.
//! - **The calls out are the original's, in its order and number.** The player's
//!   water byte (`func_8008E37C`) is asked twice and its movement class
//!   (`func_800F3ED0`) up to twice in a frame, as the C does; each is a service
//!   call that the oracle logs.
//! - **The camera's position** (`func_801107F0` of `func_800A4CA8`'s result) is
//!   read unguarded in the original: a player without a dynamic camera makes the
//!   original read through NULL. The port panics with
//!   "region tracker: the player has no dynamic camera" (DEVIATIONS row PC1,
//!   glitch candidate).

use crate::actors::framework::world::PlayerWorld;
use crate::actors::player::MovementClass;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayerStateId;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::movement::MovementWorld;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::subsystems::camera::CameraState;
use crate::subsystems::camera::dynamic::dynamic_of;
use crate::subsystems::camera::player_control::dynamic_camera_of;
use crate::world::spatial::{SpatialWorld, ZoneCursor};
use bt_core::math::vec3::Vec3;

/// The tracker of the region a player is in (R-component, INTERFACE 3.3;
/// Player +0x2C, 0x1C bytes, `core2/1E6A480.c`). 4c's `Player` holds the
/// block; the 4b function takes it beside the world and the player's slot.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RegionTracker {
    /// +0x00, +0x04: the group and volume the player was last found in.
    pub cursor: ZoneCursor,
    /// +0x08: the set of the region the player is in, -1 for none.
    pub set: i32,
    /// +0x0C: where the player was last found.
    pub position: Vec3,
    /// +0x18 \[O1\]: the camera follows whatever the tracker finds.
    pub always_follow: u8,
    /// +0x19 \[O1\]: a region was found.
    pub found: u8,
    /// +0x1A \[O1\]: a region was found in the last frame.
    pub found_last_frame: u8,
}

/// The width of the region search around the tracker's position.
const NEAR_RADIUS: i32 = 300;

/// The width of the region search around the camera.
const CAMERA_RADIUS: i32 = 900;

/// The region kinds the search asks for: 1 on the ground, 6 under water.
const KINDS_ON_LAND: i32 = 1;
const KINDS_UNDER_WATER: i32 = 6;

/// The player's movement class (4c's `MovementClass`, `func_800F3ED0`) for which
/// the tracker follows the player's position.
const FOLLOWED_MOVEMENT_CLASS: MovementClass = MovementClass(5);

/// The movement class for which the tracker finds nothing.
const UNTRACKED_MOVEMENT_CLASS: MovementClass = MovementClass(0xA);

/// The player state (`bs_getCurrentState`) for which the tracker follows the
/// player's position.
const FOLLOWED_STATE: PlayerStateId = PlayerStateId(0xB);

impl RegionTracker {
    /// F4 \[fixed\]. Whether the camera follows whatever the tracker finds
    /// (`func_80090C28`; the byte as the caller gives it, 0 or 1).
    #[doc(alias = "func_80090C28")]
    pub fn set_always_follow(&mut self, on: u8) {
        self.always_follow = on;
    }

    /// F4 \[fixed\]. The set of the region the player is in, -1 for none
    /// (`func_80090E24`) \[O4: returned as the word\]. No unit's list named this
    /// function (Q-4b3-15); `rest_camera_player_control_a` ports it.
    #[doc(alias = "func_80090E24")]
    pub fn region_set(&self) -> i32 {
        self.set
    }

    /// F4 \[fixed\]. Whether a region was found in the last frame
    /// (`func_80090E30`) \[O1: returned as the byte\]. The field has the same
    /// name; the method is the original's reader.
    #[doc(alias = "func_80090E30")]
    pub fn found_last_frame(&self) -> u8 {
        self.found_last_frame
    }
}

/// F1 \[fixed\]. Clears the tracker (no region group or volume, set -1, not
/// following, nothing found) and takes the player's own position.
#[doc(alias = "func_80090B98")]
pub fn reset_region_tracker<W: PlayerWorld + MovementWorld>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
) {
    tracker.cursor = ZoneCursor {
        group: -1,
        volume: -1,
    };
    tracker.always_follow = 0;
    tracker.set = -1;
    tracker.position = world.player_own_position(player);
    tracker.found = 0;
    tracker.found_last_frame = 0;
}

/// F2 \[fixed\]. Turns a region set on or off (`func_800CBB70` of the zone
/// bounds) \[the player is not read\]. No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_80090C00")]
pub fn set_region_set_enabled<W: SpatialWorld>(world: &mut W, set: i32, enabled: i32) {
    world.set_region_set_enabled(set, enabled);
}

/// Whether the tracker's position follows the player this frame: the camera is
/// to follow whatever is found, the player is stable, the water byte is set
/// (`underwater`), the movement class is 5 or the state is 0xB. The tests run in
/// the original's order and stop at the first that holds.
fn position_follows_player<W: PlayerWorld + LifecycleWorld + StateMachineWorld>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &RegionTracker,
    underwater: bool,
) -> bool {
    tracker.always_follow != 0
        || world.is_stable(player)
        || underwater
        || world.movement_class(player) == FOLLOWED_MOVEMENT_CLASS
        || world.current_state(player) == FOLLOWED_STATE
}

/// F3 \[fixed\]. A frame of the tracker: the found flag moves to the last
/// frame's; the position follows the player when it is asked to
/// (`position_follows_player`); a player of the movement class 0xA finds
/// nothing (the set becomes -1); else the region near the position (width 300,
/// kinds 1, or 6 under water) is looked up, and when none is found and a set is
/// stored, the region near the dynamic camera's position (width 900) if it is
/// the stored set; the set is stored, or -1.
///
/// # Panics
///
/// "region tracker: the player has no dynamic camera" when the second look-up
/// is needed and the player has none (row PC1, glitch candidate: the original
/// reads through NULL).
#[doc(alias = "func_80090C34")]
pub fn update_region_tracker<
    W: CameraState + SpatialWorld + PlayerWorld + StateMachineWorld + LifecycleWorld + MovementWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
) {
    tracker.found_last_frame = tracker.found;
    tracker.found = 0;
    let underwater = world.water_byte_of(player) != 0;
    if position_follows_player(world, player, tracker, underwater) {
        tracker.position = world.player_own_position(player);
    }
    if world.movement_class(player) == UNTRACKED_MOVEMENT_CLASS {
        tracker.set = -1;
        return;
    }
    let kinds = if world.water_byte_of(player) != 0 {
        KINDS_UNDER_WATER
    } else {
        KINDS_ON_LAND
    };
    let mut near_camera = tracker.cursor;
    let mut hit = world.in_region(&tracker.position, &mut tracker.cursor, NEAR_RADIUS, kinds);
    if hit {
        tracker.found = 1;
    } else if tracker.set != -1 {
        let camera = dynamic_camera_of(world, player)
            .expect("region tracker: the player has no dynamic camera");
        let position = dynamic_of(world, camera).position();
        hit = world.in_region(&position, &mut near_camera, CAMERA_RADIUS, kinds);
        if hit {
            if world.region_set(near_camera.group) == tracker.set {
                tracker.cursor = near_camera;
            } else {
                hit = false;
            }
        }
    }
    tracker.set = if hit {
        world.region_set(tracker.cursor.group)
    } else {
        -1
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tracker() -> RegionTracker {
        RegionTracker {
            cursor: ZoneCursor {
                group: 2,
                volume: 3,
            },
            set: 5,
            position: Vec3::ZERO,
            always_follow: 0,
            found: 1,
            found_last_frame: 0,
        }
    }

    #[test]
    fn the_follow_switch_is_the_byte_the_caller_gives() {
        let mut tracker = tracker();
        tracker.set_always_follow(1);
        assert_eq!(tracker.always_follow, 1);
        tracker.set_always_follow(255);
        assert_eq!(tracker.always_follow, 255);
    }

    #[test]
    fn the_readers_return_the_set_and_the_last_frames_flag() {
        let mut tracker = tracker();
        assert_eq!(tracker.region_set(), 5);
        assert_eq!(tracker.found_last_frame(), 0);
        tracker.set = -1;
        tracker.found_last_frame = 1;
        assert_eq!(tracker.region_set(), -1);
        assert_eq!(tracker.found_last_frame(), 1);
    }
}
