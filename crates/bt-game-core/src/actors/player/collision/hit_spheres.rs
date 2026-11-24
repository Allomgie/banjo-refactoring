//! The three hit spheres (`HitSpheres`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/collision_contact.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::PlayerSlot;
use bt_core::math::vec3::Vec3;

pub struct HitSphere<W> {
    pub radius: f32,
    pub bone: i16,
    pub anchor: Option<SphereAnchor<W>>,
    pub offset: Vec3,
    pub height: f32,
    pub orbit_radius: f32,
    pub orbit_pitch: f32,
    pub orbit_angle: f32,
}

// The block +0xCC (`LedgeMove`) has no field and no declaration (P2-70, O10).
/// +0x114 (4c's declaration, kept until `collision_contact`).
pub struct HitSpheres<W> {
    pub spheres: [HitSphere<W>; 3],
    pub saved: [HitSphere<W>; 3],
    pub has_saved: bool,
}

/// R-hook: a hit sphere's anchor.
pub type SphereAnchor<W> = fn(&mut W, PlayerSlot, i16) -> Vec3;
