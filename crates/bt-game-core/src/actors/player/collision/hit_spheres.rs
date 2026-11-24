//! The three hit spheres (`HitSpheres`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/collision_contact.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the radius getter (`func_8009E138`); the rest is the plan's rest.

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

impl<W> HitSpheres<W> {
    /// The radius of a sphere (`func_8009E138`).
    ///
    /// # Panics
    ///
    /// If the sphere is not 0 to 2: the original indexes beside the three spheres (the callers pass
    /// 0 to 2; Q-4c4-1; glitch candidate).
    #[doc(alias = "func_8009E138")]
    pub fn radius(&self, sphere: usize) -> f32 {
        self.spheres
            .get(sphere)
            .unwrap_or_else(|| panic!("hit sphere {sphere} is beside the three spheres"))
            .radius
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sphere(radius: f32) -> HitSphere<()> {
        HitSphere {
            radius,
            bone: 0,
            anchor: None,
            offset: Vec3::ZERO,
            height: 0.0,
            orbit_radius: 0.0,
            orbit_pitch: 0.0,
            orbit_angle: 0.0,
        }
    }

    fn spheres() -> HitSpheres<()> {
        HitSpheres {
            spheres: [sphere(1.0), sphere(2.0), sphere(3.0)],
            saved: [sphere(4.0), sphere(5.0), sphere(6.0)],
            has_saved: false,
        }
    }

    #[test]
    fn the_radius_is_the_spheres_not_the_saved_ones() {
        let s = spheres();
        assert_eq!((s.radius(0), s.radius(1), s.radius(2)), (1.0, 2.0, 3.0));
    }

    #[test]
    #[should_panic(expected = "hit sphere 3 is beside the three spheres")]
    fn a_fourth_sphere_is_beside_the_block() {
        let _ = spheres().radius(3);
    }
}
