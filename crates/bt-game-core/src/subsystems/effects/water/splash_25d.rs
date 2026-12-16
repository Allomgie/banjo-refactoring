//! `subsystems::effects::water::splash_25d` (TU `fx/splash25d.c`, overlay `fxsplash25d`): the flat splash, a camera-facing sprite
//! moved towards the camera.
//!
//! | Original | Rust |
//! |---|---|
//! | `fxsplash25d_entrypoint_0` | [`spawn_flat_splash`] |
//! | `func_8080002C_fxsplash25d` | [`flat_splash_emitter`] |

use super::{FLAT_SPLASH_SLOT, WaterBounds, WaterScript, run_script};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{self, Vec3};
use bt_render::particles::manager::EmitterId;

/// How far above the surface the splash starts.
const SURFACE_LIFT: f32 = 14.0;
/// How far the splash is moved towards the camera.
const CAMERA_SHIFT: f32 = 20.0;

/// F13. The emitter of a flat splash: the position at the surface plus 14, moved 20 along the flat direction to the camera (not
/// moved when the camera is straight above or below), from the shared slot 4, with the splash's script at the moved position.
///
/// # Panics
///
/// If the moved position's height is NaN, infinite or outside the `i32` range while a surface is found (the console stops at the
/// conversion; none is found while the game's lookup is a stub, G4).
#[doc(alias = "func_8080002C_fxsplash25d")]
pub fn flat_splash_emitter<W: WaterBounds>(world: &mut W, position: &Vec3) -> EmitterId {
    let mut splash_position = *position;
    let mut surface = 0;
    let mut surface_y = 0.0;
    world.surface_at(&splash_position, &mut surface, &mut surface_y);
    splash_position.y = surface_y + SURFACE_LIFT;
    let camera = world.camera_position();
    let mut to_camera = Vec3::ZERO;
    vec3::subtract(&mut to_camera, &camera, &splash_position);
    to_camera.y = 0.0;
    vec3::set_length(&mut to_camera, CAMERA_SHIFT);
    vec3::add_assign(&mut splash_position, &to_camera);
    let emitter = world.slot_emitter(FLAT_SPLASH_SLOT);
    if surface != 0 {
        let height = truncate_to_i32(splash_position.y);
        world.set_emitter_water_source(emitter, surface, height as i16);
    }
    run_script(
        world,
        emitter,
        Some(&splash_position),
        1.0,
        WaterScript::FlatSplash,
    )
}

/// F12. A flat splash at the position, with one particle.
///
/// # Panics
///
/// As [`flat_splash_emitter`].
#[doc(alias = "fxsplash25d_entrypoint_0")]
pub fn spawn_flat_splash<W: WaterBounds>(world: &mut W, position: &Vec3) {
    let emitter = flat_splash_emitter(world, position);
    world.spawn_particles(emitter, 1);
}
