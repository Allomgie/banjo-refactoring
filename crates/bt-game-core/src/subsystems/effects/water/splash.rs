//! `subsystems::effects::water::splash` (TU `fx/splash.c`, overlay `fxsplash`): the splash presets.
//!
//! | Original | Rust |
//! |---|---|
//! | `fxsplash_entrypoint_2` | [`spawn_splash`] |
//! | `fxsplash_entrypoint_1` | [`spawn_double_splash`] |
//!
//! `fxsplash_entrypoint_0`, the hook, is [`super::ripple_where_landed`].

use super::{SPLASH_SLOT, WaterBounds, WaterScript, ripple_where_landed, run_script};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;

/// The size of the double splash's first splash.
const DOUBLE_SPLASH_SIZE: f32 = 20.0;

/// F11. A splash in a box around the position, from the shared slot 1: the box runs from `-size` to `size` on both horizontal axes,
/// the emitter's floor is the position's height, a drop that lands leaves a ripple ([`ripple_where_landed`]), and the splash's
/// script runs at the position.
///
/// # Panics
///
/// If `size` or the position's height is NaN, infinite or outside the `i32` range (the console stops at the conversion).
#[doc(alias = "fxsplash_entrypoint_2")]
pub fn spawn_splash<W: WaterBounds>(world: &mut W, position: &Vec3, size: f32) -> EmitterId {
    let emitter = world.slot_emitter(SPLASH_SLOT);
    let low = truncate_to_i32(-size);
    let high = truncate_to_i32(size);
    world.set_emitter_box_range(
        emitter,
        [low as i16, 0, low as i16],
        [high as i16, 0, high as i16],
    );
    let floor = truncate_to_i32(position.y);
    world.set_emitter_min_y(emitter, floor as i16);
    world.set_bounce_hook(emitter, ripple_where_landed::<W>);
    run_script(world, emitter, Some(position), 1.0, WaterScript::Splash)
}

/// F10. A splash of size 20 and, on its emitter, a second burst.
///
/// # Panics
///
/// As [`spawn_splash`].
#[doc(alias = "fxsplash_entrypoint_1")]
pub fn spawn_double_splash<W: WaterBounds>(world: &mut W, position: &Vec3) {
    let emitter = spawn_splash(world, position, DOUBLE_SPLASH_SIZE);
    run_script(world, emitter, None, 1.0, WaterScript::SplashSecondBurst);
}
