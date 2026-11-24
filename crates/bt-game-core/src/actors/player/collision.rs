//! Collision spheres, ledge grabs, contact and the response to damage.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player::collision` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

pub mod hit_spheres;
pub mod hit_spline;
pub mod knockback;
pub mod ledge_grab;
pub mod marker;
pub mod queries;

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::PlayerSlot;
use crate::actors::player::movement::ground_tracker::GroundTracker;
use crate::subsystems::collision::mover::MoverState;
use crate::world::spatial::CollisionTriangle;
use bt_core::math::vec3::Vec3;

/// T1. The collision block (+0x94).
pub struct PlayerCollision<W> {
    pub mover: MoverState<W>,
    pub tracker: GroundTracker,
    pub motion: Vec3,
    pub target_lift: f32,
    pub target_radius: f32,
    pub contact_copy: CollisionTriangle,
    pub position: Vec3,
    pub previous_position: Vec3,
    pub displacement: Vec3,
    pub mode: CollisionMode,
    pub below_water: bool,
    pub clamped: bool,
    pub keep_position: u8,
    pub hit_count: u8,
    pub active: bool,
    pub medium: Medium,
    pub contact_is_copy: bool,
}

impl<W> Default for PlayerCollision<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            mover: Default::default(),
            tracker: Default::default(),
            motion: Default::default(),
            target_lift: Default::default(),
            target_radius: Default::default(),
            contact_copy: Default::default(),
            position: Default::default(),
            previous_position: Default::default(),
            displacement: Default::default(),
            mode: Default::default(),
            below_water: Default::default(),
            clamped: Default::default(),
            keep_position: Default::default(),
            hit_count: Default::default(),
            active: Default::default(),
            // The zeroed word is no medium (the closed enum starts at 1, O2); the lifecycle's
            // init (`func_80095AD0`, C1) sets the medium 1 before anything reads it.
            medium: Medium::Air,
            contact_is_copy: Default::default(),
        }
    }
}

/// \[O2 newtype\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CollisionMode(pub i32);
impl CollisionMode {
    pub const SWEEP: Self = Self(1);
    pub const SWEEP_IN_WATER: Self = Self(3);
    pub const CLIMB: Self = Self(5);
    pub const LEDGE: Self = Self(7);
    pub const TRACKER_ONLY: Self = Self(8);
    pub const HIT_SPLINE: Self = Self(10);
}

/// \[O2: closed\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Medium {
    Air = 1,
    Ground = 2,
    Water = 3,
    SpecialGround = 4,
}

/// F10. `player::collision`.
pub trait PlayerCollisionWorld {
    /// `func_8008E938` (outside). The player's marker.
    fn player_marker(&mut self, player: PlayerSlot) -> Option<MarkerId>;
    /// `func_8008E974`. Whether the player's marker is collidable.
    fn marker_collidable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800964DC`, `func_80096544`, `func_800966E0` (outside). The water surface's height; whether water was found; the water triangle under the player (`func_800C67E8`; P2-66, P2-81).
    fn water_height(&mut self, player: PlayerSlot) -> f32;
    fn water_found(&mut self, player: PlayerSlot) -> bool;
    fn water_triangle_of(&mut self, player: PlayerSlot) -> CollisionTriangle;
    /// `func_80096694`. The kind of surface under the player (`subsystems::collision`'s `func_800C84B0` of the floor's flags).
    fn surface_kind(&mut self, player: PlayerSlot) -> i32;
    /// `func_8009E154`. Where a hit sphere is: its hook's point, or the bone's with the offset, the height and the orbit.
    fn hit_sphere_position(&mut self, player: PlayerSlot, sphere: usize) -> Vec3;
    /// `func_800976DC`. Whether the player can grab a ledge now.
    fn can_grab_ledge(&mut self, player: PlayerSlot) -> bool;
    /// The water's flags at the player, as the word the original hands out
    /// (`func_800966E0`; 4c's `PlayerCollision::water_flags`).
    /// `g4/effects.md` F142, D-4b-5; owner: 4c group 4.
    fn water_flags(&mut self, slot: PlayerSlot) -> u32;
}
