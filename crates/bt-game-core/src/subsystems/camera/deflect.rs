//! `subsystems::camera::deflect` (TU `nc/ba/deflect.c`, overlay `ncbadeflect`; plan `4d/l1/player_camera.md`, F34 and
//! F35): pushes of the dynamic camera's next position out of a shape, so that the camera does not enter large actors
//! or objects. The player's camera calls ([`player_camera`](super::player_camera)) are their only callers.
//!
//! | Original | Item |
//! |---|---|
//! | `ncbadeflect_entrypoint_0` | [`push_out_of_cylinder`] |
//! | `ncbadeflect_entrypoint_1` | [`push_out_of_sphere`] |
//!
//! - **\[D\]** The camera is the dynamic camera, named by the [`CameraRef`] of its camera; its next position
//!   (`func_80111094`) and its velocity (`func_801110C4`) are the world's ([`DeflectServices`]), as the frame time and
//!   the primary random stream.
//! - A camera exactly at the axis (the cylinder) or the centre (the sphere) is pushed in a random direction; the
//!   draws are in x, (y,) z order, each from 0 to 1 (the C's; reproduced).

use super::CameraRef;
use bt_core::math::scalar::min_f32;
use bt_core::math::vec3::{self, Vec3};

/// How far beyond the shape the push reaches.
const MARGIN: f32 = 80.0;
/// How far beyond the cylinder's vertical band the push still acts.
const BAND_MARGIN: f32 = 40.0;

/// What the pushes ask of the rest of the game, one method per original callee that the oracle replaces by a stub
/// (R-reach).
pub trait DeflectServices {
    /// `func_80111094` (`DynamicCamera::next_position`): the position plus the velocity \[O6: the C writes it through an
    /// out-pointer\].
    fn next_position(&mut self, camera: CameraRef) -> Vec3;
    /// `func_801110C4` (`DynamicCamera::set_velocity_towards`): the velocity that moves the camera to `target`.
    fn set_velocity_towards(&mut self, camera: CameraRef, target: &Vec3);
    /// `func_800D8FF8`. The frame's time.
    fn frame_delta(&mut self) -> f32;
    /// `func_800DC0C0`. A float in 0 to 1 from the primary stream.
    fn next_unit(&mut self) -> f32;
}

/// F34. When the next position lies in the vertical band of the cylinder (`bottom` to `top` above the centre, widened
/// by 40) and within `radius + 80` of its axis: moves it outwards by `delta * speed`, at most to that reach (at the
/// axis in a random direction of positive x and z), as the dynamic camera's velocity. Returns early outside the band
/// (each bound strict, as the C) and beyond the reach (`reach * reach < dist`; equal pushes) (I3).
#[doc(alias = "ncbadeflect_entrypoint_0")]
pub fn push_out_of_cylinder<W: DeflectServices>(
    world: &mut W,
    camera: CameraRef,
    centre: &Vec3,
    top: f32,
    bottom: f32,
    radius: f32,
    speed: f32,
) {
    let mut position = world.next_position(camera);
    if position.y + BAND_MARGIN < centre.y + bottom {
        return;
    }
    if centre.y + top < position.y - BAND_MARGIN {
        return;
    }
    let mut offset = Vec3::ZERO;
    vec3::set(
        &mut offset,
        position.x - centre.x,
        0.0,
        position.z - centre.z,
    );
    let mut dist = offset.x * offset.x + offset.y * offset.y + offset.z * offset.z;
    let reach = radius + MARGIN;
    if reach * reach < dist {
        return;
    }
    dist = dist.sqrt();
    let push = min_f32(world.frame_delta() * speed, reach - dist);
    if dist == 0.0 {
        let x = world.next_unit();
        let z = world.next_unit();
        vec3::set(&mut offset, x, 0.0, z);
    }
    vec3::set_length(&mut offset, push);
    vec3::add_assign(&mut position, &offset);
    world.set_velocity_towards(camera, &position);
}

/// F35. The same for the sphere around the point `height` above the centre (at the centre a random direction of
/// positive x, y and z).
#[doc(alias = "ncbadeflect_entrypoint_1")]
pub fn push_out_of_sphere<W: DeflectServices>(
    world: &mut W,
    camera: CameraRef,
    centre: &Vec3,
    height: f32,
    radius: f32,
    speed: f32,
) {
    let mut sphere = Vec3::ZERO;
    vec3::set(&mut sphere, centre.x, centre.y + height, centre.z);
    let mut position = world.next_position(camera);
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &position, &sphere);
    let mut dist = (offset.x * offset.x + offset.y * offset.y) + offset.z * offset.z;
    let reach = radius + MARGIN;
    if reach * reach < dist {
        return;
    }
    dist = dist.sqrt();
    let push = min_f32(world.frame_delta() * speed, reach - dist);
    if dist == 0.0 {
        let x = world.next_unit();
        let y = world.next_unit();
        let z = world.next_unit();
        vec3::set(&mut offset, x, y, z);
    }
    vec3::set_length(&mut offset, push);
    vec3::add_assign(&mut position, &offset);
    world.set_velocity_towards(camera, &position);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct World {
        position: Vec3,
        delta: f32,
        units: Vec<f32>,
        pushed: Vec<Vec3>,
    }

    impl World {
        fn at(x: f32, y: f32, z: f32) -> Self {
            World {
                position: Vec3::new(x, y, z),
                delta: 1.0,
                units: vec![3.0, 4.0, 0.0],
                pushed: Vec::new(),
            }
        }
    }

    impl DeflectServices for World {
        fn next_position(&mut self, _: CameraRef) -> Vec3 {
            self.position
        }
        fn set_velocity_towards(&mut self, _: CameraRef, target: &Vec3) {
            self.pushed.push(*target);
        }
        fn frame_delta(&mut self) -> f32 {
            self.delta
        }
        fn next_unit(&mut self) -> f32 {
            self.units.remove(0)
        }
    }

    const CAMERA: CameraRef = CameraRef(0);

    fn cylinder(world: &mut World, top: f32, bottom: f32, radius: f32, speed: f32) {
        push_out_of_cylinder(world, CAMERA, &Vec3::ZERO, top, bottom, radius, speed);
    }

    #[test]
    fn the_cylinder_pushes_by_the_smaller_of_the_step_and_the_remaining_reach() {
        // Distance 50, reach 90: the step 10 is smaller than the 40 left.
        let mut world = World::at(50.0, 0.0, 0.0);
        cylinder(&mut world, 10.0, -10.0, 10.0, 10.0);
        assert_eq!(world.pushed, [Vec3::new(60.0, 0.0, 0.0)]);
        // The step 1000 is larger: the camera reaches the edge.
        let mut world = World::at(50.0, 0.0, 0.0);
        cylinder(&mut world, 10.0, -10.0, 10.0, 1000.0);
        assert_eq!(world.pushed, [Vec3::new(90.0, 0.0, 0.0)]);
    }

    #[test]
    fn the_cylinder_ignores_what_lies_beyond_the_reach_but_not_what_lies_on_it() {
        let mut world = World::at(90.0, 0.0, 0.0);
        cylinder(&mut world, 10.0, -10.0, 10.0, 10.0);
        assert_eq!(world.pushed.len(), 1);
        let mut world = World::at(90.5, 0.0, 0.0);
        cylinder(&mut world, 10.0, -10.0, 10.0, 10.0);
        assert!(world.pushed.is_empty());
    }

    #[test]
    fn the_cylinders_band_is_widened_by_40_and_each_bound_is_strict() {
        // Below: y + 40 < bottom is outside.
        let mut world = World::at(50.0, -50.0, 0.0);
        cylinder(&mut world, 10.0, -10.0, 10.0, 10.0);
        assert_eq!(world.pushed.len(), 1);
        let mut world = World::at(50.0, -50.5, 0.0);
        cylinder(&mut world, 10.0, -10.0, 10.0, 10.0);
        assert!(world.pushed.is_empty());
        // Above: top < y - 40 is outside.
        let mut world = World::at(50.0, 50.0, 0.0);
        cylinder(&mut world, 10.0, -10.0, 10.0, 10.0);
        assert_eq!(world.pushed.len(), 1);
        let mut world = World::at(50.0, 50.5, 0.0);
        cylinder(&mut world, 10.0, -10.0, 10.0, 10.0);
        assert!(world.pushed.is_empty());
    }

    #[test]
    fn the_cylinder_at_its_axis_draws_x_and_z() {
        let mut world = World::at(0.0, 0.0, 0.0);
        cylinder(&mut world, 10.0, -10.0, 10.0, 5.0);
        // Direction (3, 0, 4), length 5.
        assert_eq!(world.pushed, [Vec3::new(3.0, 0.0, 4.0)]);
        assert_eq!(world.units, [0.0]);
    }

    #[test]
    fn the_sphere_measures_from_the_point_above_the_centre() {
        let mut world = World::at(0.0, 150.0, 50.0);
        push_out_of_sphere(&mut world, CAMERA, &Vec3::ZERO, 150.0, 10.0, 10.0);
        assert_eq!(world.pushed, [Vec3::new(0.0, 150.0, 60.0)]);
        let mut world = World::at(0.0, 150.0, 90.5);
        push_out_of_sphere(&mut world, CAMERA, &Vec3::ZERO, 150.0, 10.0, 10.0);
        assert!(world.pushed.is_empty());
        let mut world = World::at(0.0, 150.0, 90.0);
        push_out_of_sphere(&mut world, CAMERA, &Vec3::ZERO, 150.0, 10.0, 10.0);
        assert_eq!(world.pushed.len(), 1);
    }

    #[test]
    fn the_sphere_at_its_centre_draws_x_y_and_z() {
        let mut world = World::at(0.0, 0.0, 0.0);
        push_out_of_sphere(&mut world, CAMERA, &Vec3::ZERO, 0.0, 10.0, 5.0);
        assert_eq!(world.pushed, [Vec3::new(3.0, 4.0, 0.0)]);
        assert!(world.units.is_empty());
    }
}
