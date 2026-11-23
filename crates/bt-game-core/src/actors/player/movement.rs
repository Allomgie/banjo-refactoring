//! Physics, position and orientation, ground and water, climbing.
//!
//! Nothing is ported here yet, except what a unit of wave 4b has to declare
//! for the calls it makes into this module (D-4b-5: a service trait that does
//! not exist yet goes where the owner's plan puts it): [`GroundTrackerRef`]
//! and [`MovementWorld`] with the methods `subsystems::collision::mover` calls
//! (`g2/collision_resolve.md` T9, R-up on 4c-4). 4c's group 4 completes both
//! (`4c/g4/movement_ground.md` T1; `4c/INTERFACE.md`, `MovementWorld`).
//!
//! The TUs this module receives are listed under
//! `bt_game::actors::player::movement` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

use crate::actors::player::PlayerSlot;
use crate::subsystems::collision::mover::MoverState;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::vec3::Vec3;

/// The handle of a player's ground tracker (the 0xA0-byte block at the
/// player's +0x94 that the mover's first word points to): the slot of the
/// player whose collision block owns it (`4c/g4/movement_ground.md` T1,
/// Q-4c4-2). **Declared by 4b's `collision_resolve`** (D-4b-5) for
/// `MoverState::ground_tracker`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroundTrackerRef(pub PlayerSlot);

/// Up-calls into the player's movement (4c's `MovementWorld`, 4c-4; Q-4b-2:
/// a service trait lives in the root file of the module it calls into).
/// **Declared by 4b's `collision_resolve`** (D-4b-5) with the eight methods the
/// collision mover calls: the six calls on the player's ground tracker, which
/// take its handle (`g2/collision_resolve.md` Q-4b2-10, answered P1-12), and
/// the player's mover state, which lives in its collision block and is read
/// and written whole (T9, APPLY_DECISIONS #8). 4c's group 4 adds the rest.
///
/// The methods carry no `doc(alias)`: they stand for 4c's functions (the
/// ground tracker's `GroundTracker` methods).
pub trait MovementWorld: Sized {
    /// The height of the tracker's floor (`func_800C6784`; 4c's
    /// `GroundTracker::floor_height`).
    fn tracker_floor_height(&mut self, tracker: GroundTrackerRef) -> f32;

    /// The normal of the tracker's floor (`func_800C675C`; 4c's
    /// `GroundTracker::floor_normal`).
    fn tracker_floor_normal(&mut self, tracker: GroundTrackerRef) -> Vec3;

    /// How high a step the tracker allows (`func_800C673C`; 4c's
    /// `GroundTracker::probe_top`).
    fn tracker_step_height(&mut self, tracker: GroundTrackerRef) -> f32;

    /// Sets the point the tracker looks below (`func_800C68AC`).
    fn set_tracker_position(&mut self, tracker: GroundTrackerRef, position: &Vec3);

    /// Sets the triangle flags the tracker's floor probe skips
    /// (`func_800C68CC`).
    fn set_tracker_skip(&mut self, tracker: GroundTrackerRef, skip: SurfaceFlags);

    /// A frame of the tracker: the floor and the water under its point
    /// (`func_800C65E0`; 4c's `update_ground_tracker`).
    fn update_tracker(&mut self, tracker: GroundTrackerRef);

    /// The player's mover state, read from its collision block whole (4c-4's
    /// `mover_state`, APPLY_DECISIONS #8; the name is P).
    fn mover_state(&mut self, player: PlayerSlot) -> MoverState<Self>;

    /// The player's mover state, written into its collision block whole
    /// (4c-4's `set_mover_state`; the name is P).
    fn set_mover_state(&mut self, player: PlayerSlot, state: MoverState<Self>);

    /// Switches the player's integrator: nothing if it is the one in use,
    /// else the old one's leave function, the store and the new one's enter
    /// function (`baphysics_set_type`; 4c's `set_physics_mode`, the mode as
    /// the word the original takes: 4c's `PlayerPhysicsMode` is not on main).
    /// Added by `g1/spatial_map.md` F17, D-4b-5; owner: 4c group 4.
    fn set_physics_mode(&mut self, player: PlayerSlot, mode: i32);
}
