//! The three hit spheres (`HitSpheres`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/collision_contact.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the radius getter (`func_8009E138`); the rest is the plan's rest.

use crate::actors::player::{Player, PlayerSlot};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;
use bt_render::animation::AnimationEvaluator;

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

impl<W> Default for HitSphere<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            radius: Default::default(),
            bone: Default::default(),
            anchor: Default::default(),
            offset: Default::default(),
            height: Default::default(),
            orbit_radius: Default::default(),
            orbit_pitch: Default::default(),
            orbit_angle: Default::default(),
        }
    }
}

// The block +0xCC (`LedgeMove`) has no field and no declaration (P2-70, O10).
/// +0x114 (4c's declaration, kept until `collision_contact`).
pub struct HitSpheres<W> {
    pub spheres: [HitSphere<W>; 3],
    pub saved: [HitSphere<W>; 3],
    pub has_saved: bool,
}

impl<W> Default for HitSpheres<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            spheres: Default::default(),
            saved: Default::default(),
            has_saved: Default::default(),
        }
    }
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

impl<W: AnimationEvaluator> Player<W> {
    /// Stores the three spheres' radii, each truncated to a whole number, in the marker block and
    /// returns them (`func_8008E4B8`; the original returns the address of the stored list).
    ///
    /// # Panics
    ///
    /// When a radius is not finite or outside the `i32` range (the console stops at the
    /// conversion).
    #[doc(alias = "func_8008E4B8")]
    pub fn hit_sphere_radii(&mut self) -> [i32; 3] {
        for sphere in 0..3 {
            self.marker.sphere_radii[sphere] = truncate_to_i32(self.hit_spheres.radius(sphere));
        }
        self.marker.sphere_radii
    }

    /// The count of hit spheres and their stored radii (`func_8008E9B8`: the original stores the
    /// address of the list through its argument and returns 3; `func_800F3B3C` and the api's
    /// `hit_sphere_count` use both).
    ///
    /// # Panics
    ///
    /// As [`Player::hit_sphere_radii`].
    #[doc(alias = "func_8008E9B8")]
    pub fn hit_sphere_list(&mut self) -> (i32, [i32; 3]) {
        (3, self.hit_sphere_radii())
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
