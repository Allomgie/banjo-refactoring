//! The three hit spheres (`HitSpheres`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/collision_contact.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the radius getter (`func_8009E138`). Wave 4c's rest ports the
//! block's setters and its save and restore (`func_8009E390`, `func_8009E474`, `func_8009E4AC`,
//! `func_8009E4E0`, `func_8009E4FC`, `func_8009E53C`, `func_8009E55C`, `func_8009E5A4`) and the
//! sphere's world position (`func_8009E154`).

use crate::actors::player::{Player, PlayerSlot, PlayersState};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};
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

/// What a hit sphere's position asks of the model: where a bone is. The one service of
/// [`hit_sphere_position`] beyond the players; [`ContactWorld`](super::marker::ContactWorld)
/// builds on it.
pub trait BoneWorld {
    /// `func_80092CDC`. Where a bone of the player's model is (the zero vector for a bone the
    /// model does not move, such as a sphere that stands at the player).
    fn bone_position(&mut self, player: PlayerSlot, bone: i32) -> Vec3;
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

impl<W> Clone for HitSphere<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W> Copy for HitSphere<W> {}

/// R-hook: a hit sphere's anchor.
pub type SphereAnchor<W> = fn(&mut W, PlayerSlot, i16) -> Vec3;

impl<W> HitSpheres<W> {
    /// The sphere `index` (the original indexes the block's array; the callers pass 0 to 2).
    ///
    /// # Panics
    ///
    /// If the sphere is not 0 to 2 (glitch candidate: the original indexes beside the spheres).
    fn sphere_mut(&mut self, index: usize) -> &mut HitSphere<W> {
        self.spheres
            .get_mut(index)
            .unwrap_or_else(|| panic!("hit sphere {index} is beside the three spheres"))
    }

    /// Sets the three spheres to their defaults: nothing saved, every sphere cleared, then the
    /// bones 1, 2 and 3 and the radii 32, 28 and 0 (`func_8009E390`).
    #[doc(alias = "func_8009E390")]
    pub fn reset(&mut self) {
        self.has_saved = false;
        for sphere in &mut self.spheres {
            sphere.radius = 0.0;
            sphere.bone = 0;
            sphere.anchor = None;
            sphere.orbit_pitch = 0.0;
            sphere.orbit_angle = 0.0;
            sphere.orbit_radius = 0.0;
            sphere.height = 0.0;
            vec3::clear(&mut sphere.offset);
        }
        self.set_bone(0, 1);
        self.set_bone(1, 2);
        self.set_bone(2, 3);
        self.set_radius(0, 32.0);
        self.set_radius(1, 28.0);
        self.set_radius(2, 0.0);
    }

    /// Takes the saved spheres back and clears the saved flag (`func_8009E474`).
    #[doc(alias = "func_8009E474")]
    pub fn restore(&mut self) {
        self.spheres = self.saved;
        self.has_saved = false;
    }

    /// Saves the spheres and sets the saved flag (`func_8009E4AC`).
    #[doc(alias = "func_8009E4AC")]
    pub fn save(&mut self) {
        self.has_saved = true;
        self.saved = self.spheres;
    }

    /// Sets the hook that gives a sphere's position (`func_8009E4E0`).
    ///
    /// # Panics
    ///
    /// If the sphere is not 0 to 2 (see [`HitSpheres::radius`]).
    #[doc(alias = "func_8009E4E0")]
    pub fn set_anchor(&mut self, sphere: usize, anchor: Option<SphereAnchor<W>>) {
        self.sphere_mut(sphere).anchor = anchor;
    }

    /// Sets the orbit of a sphere: the pitch, the angle and the radius (`func_8009E4FC`; the
    /// original stores them in this order of arguments at +0x20, +0x24 and +0x1C).
    ///
    /// # Panics
    ///
    /// If the sphere is not 0 to 2 (see [`HitSpheres::radius`]).
    #[doc(alias = "func_8009E4FC")]
    pub fn set_orbit(&mut self, sphere: usize, pitch: f32, angle: f32, radius: f32) {
        let sphere = self.sphere_mut(sphere);
        sphere.orbit_pitch = pitch;
        sphere.orbit_angle = angle;
        sphere.orbit_radius = radius;
    }

    /// Sets the height added to the sphere's position (`func_8009E53C`).
    ///
    /// # Panics
    ///
    /// If the sphere is not 0 to 2 (see [`HitSpheres::radius`]).
    #[doc(alias = "func_8009E53C")]
    pub fn set_height(&mut self, sphere: usize, height: f32) {
        self.sphere_mut(sphere).height = height;
    }

    /// Sets the radius of a sphere; a radius of 0 (also -0.0) removes its hook (`func_8009E55C`).
    ///
    /// # Panics
    ///
    /// If the sphere is not 0 to 2 (see [`HitSpheres::radius`]).
    #[doc(alias = "func_8009E55C")]
    pub fn set_radius(&mut self, sphere: usize, radius: f32) {
        self.sphere_mut(sphere).radius = radius;
        if radius == 0.0 {
            self.set_anchor(sphere, None);
        }
    }

    /// Sets the bone of a sphere; the original stores the low 16 bits (`func_8009E5A4`).
    ///
    /// # Panics
    ///
    /// If the sphere is not 0 to 2 (see [`HitSpheres::radius`]).
    #[doc(alias = "func_8009E5A4")]
    pub fn set_bone(&mut self, sphere: usize, bone: i32) {
        self.sphere_mut(sphere).bone = bone as i16;
    }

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

/// Where a hit sphere is (`func_8009E154`): its hook's point; else the bone's, with the offset
/// the sphere keeps turned to the player (a bone at the origin) or the offset the point has from
/// the player stored in the sphere (a bone elsewhere); then the height, the orbit and the player's
/// displacement.
///
/// # Panics
///
/// If the sphere is not 0 to 2 (see [`HitSpheres::radius`]).
#[doc(alias = "func_8009E154")]
pub fn hit_sphere_position<W: PlayersState + BoneWorld>(
    world: &mut W,
    slot: PlayerSlot,
    sphere: usize,
) -> Vec3 {
    let (anchor, bone, offset, height, orbit_radius, orbit_pitch, orbit_angle) = {
        let sphere = world
            .player(slot)
            .hit_spheres
            .spheres
            .get(sphere)
            .unwrap_or_else(|| panic!("hit sphere {sphere} is beside the three spheres"));
        (
            sphere.anchor,
            sphere.bone,
            sphere.offset,
            sphere.height,
            sphere.orbit_radius,
            sphere.orbit_pitch,
            sphere.orbit_angle,
        )
    };
    let mut pos;
    if let Some(anchor) = anchor {
        pos = anchor(world, slot, bone);
    } else {
        pos = world.bone_position(slot, i32::from(bone));
        let player = world.player(slot);
        let mut base = player.position.get();
        let shift = player.model.offset();
        let (pitch, yaw) = (player.pitch.get(), player.yaw.get());
        vec3::add_assign(&mut base, &shift);
        let mut rel = Vec3::ZERO;
        if vec3::is_zero(&pos) {
            vec3::copy(&mut rel, &offset);
            let turned = rel;
            vec3::rotate_x(&mut rel, &turned, pitch);
            let turned = rel;
            vec3::rotate_y(&mut rel, &turned, yaw);
            vec3::add(&mut pos, &base, &rel);
        } else {
            vec3::subtract(&mut rel, &pos, &base);
            let turned = rel;
            vec3::rotate_y(&mut rel, &turned, -yaw);
            let turned = rel;
            vec3::rotate_x(&mut rel, &turned, -pitch);
            let kept = &mut world.player_mut(slot).hit_spheres.sphere_mut(sphere).offset;
            vec3::copy(kept, &rel);
        }
    }
    pos.y += height;
    let player = world.player(slot);
    if orbit_radius != 0.0 {
        let angle = normalize_degrees(player.yaw.get() + orbit_angle);
        let mut orbit = Vec3::ZERO;
        vec3::rotate_x_then_y(&mut orbit, orbit_pitch, angle, 0.0, 0.0, orbit_radius);
        vec3::add_assign(&mut pos, &orbit);
    }
    let displacement = player.collision.displacement();
    vec3::add_assign(&mut pos, &displacement);
    pos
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

    #[test]
    fn reset_sets_the_defaults_and_forgets_the_saved_spheres() {
        let mut s = spheres();
        s.has_saved = true;
        s.spheres[1].height = 9.0;
        s.spheres[1].offset = Vec3::new(1.0, 2.0, 3.0);
        s.spheres[2].orbit_radius = 4.0;
        s.spheres[0].anchor = Some(|_, _, _| Vec3::ZERO);
        s.reset();
        assert!(!s.has_saved);
        let radii = [s.radius(0), s.radius(1), s.radius(2)];
        assert_eq!(radii, [32.0, 28.0, 0.0]);
        assert_eq!(
            [s.spheres[0].bone, s.spheres[1].bone, s.spheres[2].bone],
            [1, 2, 3]
        );
        assert!(s.spheres.iter().all(|sphere| sphere.anchor.is_none()
            && sphere.height == 0.0
            && sphere.orbit_radius == 0.0
            && sphere.orbit_pitch == 0.0
            && sphere.orbit_angle == 0.0
            && sphere.offset == Vec3::ZERO));
        assert_eq!(s.saved[0].radius, 4.0, "the saved spheres stay");
    }

    #[test]
    fn save_and_restore_swap_the_spheres_and_the_flag() {
        let mut s = spheres();
        s.save();
        assert!(s.has_saved);
        assert_eq!(s.saved[2].radius, 3.0);
        s.spheres[0].radius = 99.0;
        s.restore();
        assert!(!s.has_saved);
        assert_eq!(s.radius(0), 1.0);
    }

    #[test]
    fn the_setters_store_each_in_its_field() {
        let mut s = spheres();
        s.set_orbit(1, 10.0, 20.0, 30.0);
        s.set_height(1, 5.0);
        s.set_bone(1, 0x1_0007);
        let sphere = &s.spheres[1];
        assert_eq!(
            (sphere.orbit_pitch, sphere.orbit_angle, sphere.orbit_radius),
            (10.0, 20.0, 30.0)
        );
        assert_eq!((sphere.height, sphere.bone), (5.0, 7));
        assert_eq!(s.spheres[0].height, 0.0);
    }

    #[test]
    fn a_radius_of_zero_removes_the_anchor_and_another_keeps_it() {
        let mut s = spheres();
        s.set_anchor(0, Some(|_, _, _| Vec3::ZERO));
        s.set_radius(0, 5.0);
        assert!(s.spheres[0].anchor.is_some());
        s.set_radius(0, -0.0);
        assert!(s.spheres[0].anchor.is_none());
        assert_eq!(s.radius(0), -0.0);
    }

    #[test]
    #[should_panic(expected = "hit sphere 3 is beside the three spheres")]
    fn a_setter_of_a_fourth_sphere_is_beside_the_block() {
        spheres().set_height(3, 1.0);
    }

    use crate::actors::player::test_world::TestWorld;
    use bt_core::math::trig::{SINE_TABLE_LEN, SineTable, TWO_PI};

    /// Installs the sine table of the tests (the one of `subsystems::camera::shakes`: `f32::sin`,
    /// the quarter points exact; installing the same table twice is accepted).
    fn install_test_sine_table() {
        let words: Vec<u32> = (0..SINE_TABLE_LEN)
            .map(|k| {
                let exact = match k {
                    0 | 1024 => Some(0.0),
                    512 => Some(1.0),
                    1536 => Some(-1.0),
                    _ => None,
                };
                exact
                    .unwrap_or_else(|| (k as f32 * TWO_PI / SINE_TABLE_LEN as f32).sin())
                    .to_bits()
            })
            .collect();
        SineTable::from_words(&words).expect("2048 words").install();
    }

    impl BoneWorld for TestWorld {
        fn bone_position(&mut self, _player: PlayerSlot, bone: i32) -> Vec3 {
            Vec3::new(10.0 * bone as f32, 0.0, 0.0)
        }
    }

    fn world() -> TestWorld {
        install_test_sine_table();
        let mut world = TestWorld::default();
        let mut player = Player::new(PlayerSlot(0));
        player.position.current = Vec3::new(100.0, 50.0, -20.0);
        player.hit_spheres.spheres[0].bone = 0;
        player.hit_spheres.spheres[1].bone = 2;
        world.players.slots[0] = Some(Box::new(player));
        world
    }

    #[test]
    fn a_bone_at_the_origin_places_the_spheres_offset_at_the_player() {
        let mut world = world();
        let player = world.players.slots[0].as_mut().expect("player");
        player.hit_spheres.spheres[0].offset = Vec3::new(1.0, 2.0, 3.0);
        player.hit_spheres.spheres[0].height = 4.0;
        player.collision.displacement = Vec3::new(0.5, 0.25, 0.125);
        let at = hit_sphere_position(&mut world, PlayerSlot(0), 0);
        assert_eq!(at, Vec3::new(101.5, 56.25, -16.875));
        let offset = world.players.slots[0]
            .as_ref()
            .expect("player")
            .hit_spheres
            .spheres[0]
            .offset;
        assert_eq!(offset, Vec3::new(1.0, 2.0, 3.0), "the offset is kept");
    }

    #[test]
    fn a_bone_elsewhere_gives_its_point_and_stores_the_offset_from_the_player() {
        let mut world = world();
        let player = world.players.slots[0].as_mut().expect("player");
        player.model.offset = Vec3::new(0.0, 10.0, 0.0);
        let at = hit_sphere_position(&mut world, PlayerSlot(0), 1);
        assert_eq!(at, Vec3::new(20.0, 0.0, 0.0));
        let offset = world.players.slots[0]
            .as_ref()
            .expect("player")
            .hit_spheres
            .spheres[1]
            .offset;
        assert_eq!(offset, Vec3::new(20.0 - 100.0, 0.0 - 60.0, 0.0 + 20.0));
    }

    #[test]
    fn the_orbit_adds_a_vector_of_its_radius() {
        let mut world = world();
        let player = world.players.slots[0].as_mut().expect("player");
        player.hit_spheres.spheres[1].orbit_radius = 7.0;
        player.hit_spheres.spheres[1].orbit_pitch = 30.0;
        player.hit_spheres.spheres[1].orbit_angle = 45.0;
        let at = hit_sphere_position(&mut world, PlayerSlot(0), 1);
        let moved = Vec3::new(at.x - 20.0, at.y, at.z);
        let length = (moved.x * moved.x + moved.y * moved.y + moved.z * moved.z).sqrt();
        assert!((length - 7.0).abs() < 1e-3, "{length}");
    }

    #[test]
    fn an_anchor_gives_the_position_instead_of_the_bone() {
        let mut world = world();
        let player = world.players.slots[0].as_mut().expect("player");
        player.hit_spheres.spheres[0].anchor =
            Some(|_, slot, bone| Vec3::new(f32::from(bone), slot.0 as f32, 7.0));
        player.hit_spheres.spheres[0].bone = 3;
        player.hit_spheres.spheres[0].height = 2.0;
        let at = hit_sphere_position(&mut world, PlayerSlot(0), 0);
        assert_eq!(at, Vec3::new(3.0, 2.0, 7.0));
        let offset = world.players.slots[0]
            .as_ref()
            .expect("player")
            .hit_spheres
            .spheres[0]
            .offset;
        assert_eq!(
            offset,
            Vec3::ZERO,
            "the anchor path does not store an offset"
        );
    }

    #[test]
    #[should_panic(expected = "hit sphere 3 is beside the three spheres")]
    fn the_position_of_a_fourth_sphere_is_beside_the_block() {
        hit_sphere_position(&mut world(), PlayerSlot(0), 3);
    }
}
