//! `subsystems::effects::water::ripple` (TU `fx/ripple.c`, overlay `fxripple`): the ripples of five sizes on a water surface.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_fxripple` | [`find_water_surface`] |
//! | `func_80800094_fxripple` | [`ripple_at`] |
//! | `fxripple_entrypoint_0` | [`spawn_ripple`] |
//! | `fxripple_entrypoint_1` | [`spawn_ripple_with_flags`] |
//! | `fxripple_entrypoint_2` | [`place_ripple`] |
//! | `fxripple_entrypoint_3` | [`place_ripple_with_flags`] |
//! | `fxripple_entrypoint_4` | [`set_ripple_height`] |
//!
//! - **\[D\]** `func_80800094_fxripple` is K&R (three registers); the entry points 1 and 3 call it without setting any register, so
//!   they pass their own three arguments on: the port's functions take the size, the position and the flags.
//! - **\[G\]** The size indexes a table of five scripts; the original reads past it for any other size (a wild pointer), the port
//!   panics ([`RIPPLE_SIZE_SCRIPTS`]).

use super::{RIPPLE_SLOT, WaterBounds, WaterScript, run_script};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;

/// How far above and below the position the map is searched for the water.
const SEARCH_REACH: f32 = 50.0;
/// How far above the surface the ripple floats.
const RIPPLE_LIFT: f32 = 3.0;

/// The size of a ripple, an index into [`RIPPLE_SIZE_SCRIPTS`] (open set: the callers pass what they have).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RippleSize(pub i32);

/// The script of each ripple size (ROM content of the overlay, named by symbol).
pub const RIPPLE_SIZE_SCRIPTS: [WaterScript; 5] = [
    WaterScript::RippleSize0,
    WaterScript::RippleSize1,
    WaterScript::RippleSize2,
    WaterScript::RippleSize3,
    WaterScript::RippleSize4,
];

/// F3. Finds the water surface at the position and sets the position's height to it: with a water flag (`water` not 0) the
/// position moves up by 1, else the map is searched 50 either way and nothing found means no ripple (`false`). `surface` is the
/// water surface the lookup found (0 for none; it is never found while the game's lookup is a stub, G4).
#[doc(alias = "func_80800000_fxripple")]
pub fn find_water_surface<W: WaterBounds>(
    world: &mut W,
    position: &mut Vec3,
    water: u32,
    surface: &mut i32,
) -> bool {
    *surface = 0;
    let mut water = water;
    if water != 0 {
        position.y += 1.0;
    } else {
        water = world.snap_to_map(position, SEARCH_REACH);
        if water == 0 {
            return false;
        }
    }
    let mut height = 0.0;
    if world.surface_below(position, water, surface, &mut height) {
        position.y = height;
    }
    true
}

/// F4. The emitter of a ripple of a size at the position: the water surface is found at a copy of the position (nothing found:
/// `None`), the copy floats 3 above it, and the shared slot 3 runs the part every ripple has at the copy and then the size's script
/// (without a position).
///
/// # Panics
///
/// If the size is outside 0 to 4 (the original reads a wild pointer, after the first script has run), or if the copy's height is
/// NaN, infinite or outside the `i32` range while a surface is found (none is found while the game's lookup is a stub, G4).
#[doc(alias = "func_80800094_fxripple")]
pub fn ripple_at<W: WaterBounds>(
    world: &mut W,
    size: RippleSize,
    position: &Vec3,
    water: u32,
) -> Option<EmitterId> {
    let mut ripple_position = *position;
    let mut surface = 0;
    if !find_water_surface(world, &mut ripple_position, water, &mut surface) {
        return None;
    }
    ripple_position.y += RIPPLE_LIFT;
    let emitter = world.slot_emitter(RIPPLE_SLOT);
    if surface != 0 {
        let height = truncate_to_i32(ripple_position.y);
        world.set_emitter_water_source(emitter, surface, height as i16);
    } else {
        world.set_emitter_water_source(emitter, 0, 0);
    }
    run_script(
        world,
        emitter,
        Some(&ripple_position),
        1.0,
        WaterScript::RippleCommon,
    );
    let script = usize::try_from(size.0)
        .ok()
        .and_then(|index| RIPPLE_SIZE_SCRIPTS.get(index))
        .copied()
        .expect("ripple size outside the table");
    run_script(world, emitter, None, 1.0, script);
    Some(emitter)
}

/// F5. A ripple of a size at the position, one particle of it spawned.
///
/// # Panics
///
/// As [`ripple_at`].
#[doc(alias = "fxripple_entrypoint_0")]
pub fn spawn_ripple<W: WaterBounds>(world: &mut W, size: RippleSize, position: &Vec3) {
    if let Some(emitter) = ripple_at(world, size, position, 0) {
        world.spawn_particles(emitter, 1);
    }
}

/// F6. As [`spawn_ripple`], with the water's flags: not 0 means the position is already in the water (no map search).
///
/// # Panics
///
/// As [`ripple_at`].
#[doc(alias = "fxripple_entrypoint_1")]
pub fn spawn_ripple_with_flags<W: WaterBounds>(
    world: &mut W,
    size: RippleSize,
    position: &Vec3,
    flags: u32,
) {
    if let Some(emitter) = ripple_at(world, size, position, flags) {
        world.spawn_particles(emitter, 1);
    }
}

/// F7. A ripple of a size at the position, with no particle spawned.
///
/// No caller in the game (decomp `dd255b2`).
///
/// # Panics
///
/// As [`ripple_at`].
#[doc(alias = "fxripple_entrypoint_2")]
pub fn place_ripple<W: WaterBounds>(world: &mut W, size: RippleSize, position: &Vec3) {
    ripple_at(world, size, position, 0);
}

/// F8. As [`place_ripple`], with the water's flags.
///
/// No caller in the game (decomp `dd255b2`).
///
/// # Panics
///
/// As [`ripple_at`].
#[doc(alias = "fxripple_entrypoint_3")]
pub fn place_ripple_with_flags<W: WaterBounds>(
    world: &mut W,
    size: RippleSize,
    position: &Vec3,
    flags: u32,
) {
    ripple_at(world, size, position, flags);
}

/// F9. Sets the height of the ripple slot's emitter (cut to a whole number, then to 16 bits).
///
/// No caller in the game (decomp `dd255b2`).
///
/// # Panics
///
/// If `height` is NaN, infinite or outside the `i32` range (the console stops at the conversion).
#[doc(alias = "fxripple_entrypoint_4")]
pub fn set_ripple_height<W: WaterBounds>(world: &mut W, height: f32) {
    let emitter = world.slot_emitter(RIPPLE_SLOT);
    let whole = truncate_to_i32(height);
    world.set_emitter_origin_height(emitter, whole as i16);
}
