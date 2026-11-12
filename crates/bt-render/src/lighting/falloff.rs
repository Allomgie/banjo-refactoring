//! The fixed point that the vertex shading of the map's point lights shares:
//! a light in whole units with its radii in the scale of the falloff, the
//! distance of a vertex, and the weight of a light at a vertex.
//!
//! Three modes shade vertices with point lights in integer arithmetic: the
//! point-light mode of the models ([`super::point_lights`],
//! `core2/1EE8100.c`), the additive glow ([`super::glow`],
//! `core2/1EE8B70.c`) and the cell grid of the map's own vertices
//! ([`super::map_point_lights`], overlay `rtlight`). Each keeps a light in
//! the same form, [`FixedLight`]: the position truncated to whole units, the
//! inner radius times [`RADIUS_SCALE`], the outer radius squared and the
//! falloff factor in the scale of [`INVERSE_RANGE_SCALE`]; and each measures
//! a vertex's distance the same way ([`squared_distance`],
//! [`fixed_distance`]).
//!
//! The weight of a light differs in one place. The glow and the grid take
//! the falloff term times 4 ([`FixedRadii::additive_weight`]); the
//! point-light mode keeps only the low 16 bits of the term, sign-extended,
//! before it scales it (`(term << 16) >> 14`,
//! [`FixedRadii::shading_weight`]). The two agree while the term fits in an
//! `i16`.
//!
//! The point-light mode calls `sqrtf` for a squared distance of 0 where the
//! other two skip it; the root of 0 is 0, so [`fixed_distance`] serves all
//! three.

use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;

/// The factor from a distance or a radius to the fixed point of the
/// shading.
pub const RADIUS_SCALE: f32 = 256.0;

/// The scale of the falloff factor: `1.0` in 2.14.
pub const INVERSE_RANGE_SCALE: f32 = 16384.0;

/// The full strength of a light: `1.0` in 16.16.
pub const FULL_SCALE: i32 = 0x10000;

/// The falloff term at the inner radius: `1.0` in 2.14.
pub const FALLOFF_ONE: i32 = 0x4000;

/// The radii of a light in the fixed point of the shading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FixedRadii {
    /// The inner radius times [`RADIUS_SCALE`].
    pub inner: i32,
    /// The outer radius squared.
    pub radius_squared: i32,
    /// [`INVERSE_RANGE_SCALE`] divided by the width of the falloff ring.
    pub falloff: i32,
}

impl FixedRadii {
    /// The falloff term at `distance` (in the fixed point of
    /// [`fixed_distance`]) beyond the inner radius: [`FALLOFF_ONE`] at the
    /// inner radius, falling to 0 at the outer one. It wraps, as the
    /// original's 32-bit arithmetic does.
    fn falloff_term(&self, distance: i32) -> i32 {
        FALLOFF_ONE.wrapping_sub(self.falloff.wrapping_mul(distance.wrapping_sub(self.inner)) >> 8)
    }

    /// The weight of the light at a vertex whose squared distance is
    /// `squared`, as the glow and the grid compute it: `None` from the outer
    /// radius on, [`FULL_SCALE`] up to the inner radius, and the falloff
    /// term times 4 in between.
    ///
    /// # Panics
    ///
    /// Where the console stops: a negative `squared` (a sum that wrapped)
    /// below the outer radius squared has no root ([`truncate_to_i32`]).
    pub fn additive_weight(&self, squared: i32) -> Option<i32> {
        if squared >= self.radius_squared {
            return None;
        }
        let distance = fixed_distance(squared);
        Some(if self.inner < distance {
            self.falloff_term(distance).wrapping_shl(2)
        } else {
            FULL_SCALE
        })
    }

    /// The weight of the light at a vertex whose squared distance is
    /// `squared`, as the point-light mode computes it: as
    /// [`FixedRadii::additive_weight`], but the falloff term keeps only its
    /// low 16 bits, sign-extended, before it is scaled.
    ///
    /// # Panics
    ///
    /// As [`FixedRadii::additive_weight`].
    pub fn shading_weight(&self, squared: i32) -> Option<i32> {
        if squared >= self.radius_squared {
            return None;
        }
        let distance = fixed_distance(squared);
        Some(if self.inner < distance {
            self.falloff_term(distance).wrapping_shl(16) >> 14
        } else {
            FULL_SCALE
        })
    }
}

/// A light in a model's space, in the fixed point of the shading: 36 bytes
/// of an entry in the original (position `+0x00`, radii `+0x0C`, colour
/// `+0x18`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FixedLight {
    /// The position, in whole units (`+0x00`).
    pub position: [i32; 3],
    /// The radii (`+0x0C`).
    pub radii: FixedRadii,
    /// The colour (`+0x18`).
    pub color: [i32; 3],
}

impl FixedLight {
    /// Stores a light converted to a model's space: the position
    /// `in_model`, the inner and outer radius divided by the model's
    /// `scale`, and the colour (the shared part of `func_8010E924` and
    /// `func_8010F384`).
    ///
    /// One store after the other, as the original: a stop of the console at
    /// a conversion leaves the earlier stores in place.
    ///
    /// # Panics
    ///
    /// At a float conversion where the console stops ([`truncate_to_i32`]).
    pub(super) fn store_in_model_space(
        &mut self,
        in_model: &Vec3,
        radii: [f32; 2],
        scale: f32,
        color: [i32; 3],
    ) {
        self.position[0] = truncate_to_i32(in_model.x);
        self.position[1] = truncate_to_i32(in_model.y);
        self.position[2] = truncate_to_i32(in_model.z);
        let inner = radii[0] / scale;
        let outer = radii[1] / scale;
        self.radii.inner = truncate_to_i32(inner * RADIUS_SCALE);
        self.radii.radius_squared = truncate_to_i32(outer * outer);
        self.radii.falloff = truncate_to_i32(INVERSE_RANGE_SCALE / (outer - inner));
        self.color = color;
    }
}

/// The squared length of the offset from a vertex to a light, in the
/// original's order of operations (32 bits, wrapping).
pub fn squared_distance(light: &[i32; 3], vertex: &[i16; 3]) -> i32 {
    let dx = light[0].wrapping_sub(i32::from(vertex[0]));
    let dy = light[1].wrapping_sub(i32::from(vertex[1]));
    let dz = light[2].wrapping_sub(i32::from(vertex[2]));
    dx.wrapping_mul(dx)
        .wrapping_add(dy.wrapping_mul(dy))
        .wrapping_add(dz.wrapping_mul(dz))
}

/// The distance for a squared distance, times [`RADIUS_SCALE`] and
/// truncated; 0 stays 0.
///
/// # Panics
///
/// Where the console stops: a negative `squared` has no root
/// ([`truncate_to_i32`]).
pub fn fixed_distance(squared: i32) -> i32 {
    if squared == 0 {
        0
    } else {
        truncate_to_i32((squared as f32).sqrt() * RADIUS_SCALE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn radii() -> FixedRadii {
        FixedRadii {
            inner: 10 * 256,
            radius_squared: 100 * 100,
            falloff: 16384 / 90,
        }
    }

    #[test]
    fn the_weights_are_full_inside_and_none_outside() {
        let radii = radii();
        assert_eq!(radii.additive_weight(0), Some(FULL_SCALE));
        assert_eq!(radii.shading_weight(5 * 5), Some(FULL_SCALE));
        assert_eq!(radii.additive_weight(100 * 100), None);
        assert_eq!(radii.shading_weight(100 * 100), None);
    }

    #[test]
    fn the_weights_agree_while_the_term_fits_sixteen_bits() {
        let radii = radii();
        for distance in 11..100 {
            let squared = distance * distance;
            assert_eq!(
                radii.additive_weight(squared),
                radii.shading_weight(squared)
            );
        }
    }

    #[test]
    fn the_shading_weight_keeps_the_low_sixteen_bits() {
        // A falloff factor so large that the term leaves the i16 range.
        let radii = FixedRadii {
            inner: 0,
            radius_squared: i32::MAX,
            falloff: -(1 << 20),
        };
        let squared = 4;
        let term =
            FALLOFF_ONE.wrapping_sub(radii.falloff.wrapping_mul(fixed_distance(squared)) >> 8);
        assert_eq!(radii.additive_weight(squared), Some(term << 2));
        assert_eq!(
            radii.shading_weight(squared),
            Some(i32::from(term as i16) << 2)
        );
        assert_ne!(
            radii.additive_weight(squared),
            radii.shading_weight(squared)
        );
    }

    #[test]
    fn the_squared_distance_wraps() {
        assert_eq!(squared_distance(&[3, 4, 0], &[0, 0, 0]), 25);
        // 46341 squared is just above i32::MAX.
        assert!(squared_distance(&[46_341, 0, 0], &[0, 0, 0]) < 0);
    }
}
