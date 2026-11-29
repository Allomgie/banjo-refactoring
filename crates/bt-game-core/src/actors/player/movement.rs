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

pub mod climb_target;
pub mod flight;
pub mod flight_boost;
pub mod ground_tracker;
pub mod modes;
pub mod physics;
pub mod pitch;
pub mod position;
pub mod roll;
pub mod root_motion;
pub mod swim;
pub mod traction;
pub mod turning;
pub mod water;
pub mod yaw;

use crate::actors::player::PlayerPhysicsMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::TurnMode;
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

/// T3. ROM content of the movement (R-1.10), read at boot and held by the world: the physics'
/// defaults (`D_80117EF0`, `D_80117EF4`), and (the ground plan's rest) the up-facing normal of a
/// tracker without a floor, the prop kinds a climb can step onto and the splash's pitch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MovementData {
    /// `D_8011A890`: the normal the tracker stores when it finds no floor.
    pub no_floor_normal: Vec3,
    /// `D_80117EB0`: the prop kinds the climb search looks for.
    pub climb_props: climb_target::ClimbPropList,
    /// `D_80125490`: the low end of the pitch of the entry splash's sound (the high end is the
    /// code's 0.75).
    pub splash_pitch: f32,
    /// `D_80117EF0`.
    pub default_gravity: f32,
    /// `D_80117EF4`.
    pub default_terminal_velocity: f32,
}

/// A state accessor of the movement's ROM content (`movement_ground.md` T3).
pub trait MovementDataAccess {
    /// The movement's ROM content.
    fn movement_data(&self) -> &MovementData;
}

/// F9. `player::movement`.
pub trait MovementWorld: Sized {
    /// `func_8009C128` (for a caller outside the player). Where the player is.
    fn player_own_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `yaw_get` (for a caller outside the player). The player's yaw.
    fn player_own_yaw(&mut self, player: PlayerSlot) -> f32;
    /// `baphysics_set_type`. Changes the integrator: nothing if it is the same; else the old one's leave function, the store, the new one's enter function.
    fn set_physics_mode(&mut self, player: PlayerSlot, mode: PlayerPhysicsMode);
    /// `func_8009BAF4` (outside). The integrator in use.
    fn physics_mode(&mut self, player: PlayerSlot) -> PlayerPhysicsMode;
    /// `func_8009D2E4` (outside). The turn mode.
    fn turn_mode(&mut self, player: PlayerSlot) -> TurnMode;
    /// `_bamovespline_entrypoint_0`. The direction of the path the player moves along; straight up off a path.
    fn path_tangent(&mut self, player: PlayerSlot) -> Vec3;
    /// `_bamovespline_entrypoint_8`, `_bamovespline_entrypoint_9`. Put the path movement into its mode 2; into its mode 4 at a progress.
    fn leave_path(&mut self, player: PlayerSlot);
    fn enter_path_at(&mut self, player: PlayerSlot, progress: f32);
    /// `func_800C65E0`. A frame of a ground tracker: the floor and the water under its point; the tracker reached by its handle (P1-12, 4c-4's F8).
    fn update_ground_tracker(&mut self, tracker: GroundTrackerRef);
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
    /// The player's mover state, read from its collision block whole (4c-4's
    /// `mover_state`, APPLY_DECISIONS #8; the name is P).
    fn mover_state(&mut self, player: PlayerSlot) -> MoverState<Self>;
    /// The player's mover state, written into its collision block whole
    /// (4c-4's `set_mover_state`; the name is P).
    fn set_mover_state(&mut self, player: PlayerSlot, state: MoverState<Self>);
}
