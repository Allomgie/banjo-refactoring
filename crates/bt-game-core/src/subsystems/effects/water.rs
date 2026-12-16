//! `subsystems::effects::water` (TUs `fx/airbub.c`, `fx/ripple.c`, `fx/splash.c`, `fx/splash25d.c`, wave 4d, unit
//! `l5/water_presets`; the smoke puff of `fx/dlsmoke.c` is [`super::smoke_puff`]): the water presets. Each is a short sequence of
//! calls into the particle system: the air bubbles in a box that pop into ripples at a ceiling height
//! ([`air_bubbles`]), the ripples of five sizes on a water surface ([`ripple`]), the splashes that leave ripples where their drops
//! land ([`splash`]) and the flat splash moved towards the camera ([`splash_25d`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `fxairbub_entrypoint_0`, `fxsplash_entrypoint_0` | [`ripple_where_landed`] |
//!
//! The presets are free functions over the narrow [`WaterServices`] (one method per original callee that [`ParticleWorld`] does not
//! already have); the `EffectsWorld` methods of the root forward to them. The scripts the presets run are
//! ROM content of their overlays, named by symbol ([`WaterScript`]); the world resolves them.
//!
//! # Equivalence decisions
//!
//! - **\[D\] The services** are one narrow trait (the plan names `ParticleWorld`, `CollisionWorld` and `CameraWorld`; none of them
//!   has the emitter's setters, the camera's position or the scripts). The three surface lookups are services too, one per
//!   original callee: the world forwards them to `subsystems::collision::queries`, whose `surface_below` and `surface_at` are
//!   stubs while G4 stands (they find no surface, so the water source is never set in the game).
//! - **\[D\] The result of a preset** is the result of its last script call (the original's `v0` is left as that call returned it);
//!   it is the slot's emitter in the game.
//! - **The pop hook** of the air bubbles and of the splash is the same function ([`ripple_where_landed`]); it is passed as a plain
//!   function pointer ([`BounceHook`]).

use crate::actors::framework::world::{ParticleScriptRef, ParticleWorld};
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;

pub mod air_bubbles;
pub mod ripple;
pub mod splash;
pub mod splash_25d;

#[cfg(test)]
#[path = "water_tests.rs"]
mod tests;

/// The function an emitter runs when a particle lands (`func_800BA544`): the world and the particle's position.
pub type BounceHook<W> = fn(&mut W, &Vec3);

/// The shared emitter slot of the splash.
pub const SPLASH_SLOT: u32 = 1;
/// The shared emitter slot of the air bubbles.
pub const AIR_BUBBLE_SLOT: u32 = 2;
/// The shared emitter slot of the ripples.
pub const RIPPLE_SLOT: u32 = 3;
/// The shared emitter slot of the flat splash.
pub const FLAT_SPLASH_SLOT: u32 = 4;

/// A particle script of the water presets (ROM content of their overlays, named by symbol).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaterScript {
    /// `D_80800100_fxairbub`.
    AirBubbles,
    /// `D_80800144_fxsplash`.
    Splash,
    /// `D_80800130_fxsplash`: the second burst of the double splash.
    SplashSecondBurst,
    /// `D_80800110_fxsplash25d`.
    FlatSplash,
    /// `D_80800050_fxdlsmoke`.
    SmokePuff,
    /// `D_80800334_fxripple`: the part every ripple runs.
    RippleCommon,
    /// `D_80800280_fxripple`: size 0.
    RippleSize0,
    /// `D_808002A0_fxripple`: size 1.
    RippleSize1,
    /// `D_808002C0_fxripple`: size 2.
    RippleSize2,
    /// `D_808002E0_fxripple`: size 3.
    RippleSize3,
    /// `D_80800300_fxripple`: size 4.
    RippleSize4,
}

/// What the water presets ask of the world beyond [`ParticleWorld`], one method per original callee that the
/// oracle replaces by a stub.
pub trait WaterServices: Sized {
    /// `func_800BA568`: the emitter's ceiling.
    fn set_emitter_max_y(&mut self, emitter: EmitterId, max_y: i16);
    /// `func_800BA4D0`: the emitter's floor.
    fn set_emitter_min_y(&mut self, emitter: EmitterId, min_y: i16);
    /// `func_800BA6B0`: the box the emitter's particles start in.
    fn set_emitter_box_range(&mut self, emitter: EmitterId, min: [i16; 3], max: [i16; 3]);
    /// `func_800BA544`: the function the emitter runs when a particle lands.
    fn set_bounce_hook(&mut self, emitter: EmitterId, hook: BounceHook<Self>);
    /// `func_800BA660`: the source of the water's height and the offset from it.
    fn set_emitter_water_source(&mut self, emitter: EmitterId, source: i32, offset: i16);
    /// `func_800BA5D0`: the height of the emitter's origin.
    fn set_emitter_origin_height(&mut self, emitter: EmitterId, height: i16);
    /// `func_800FB2AC`: moves the position to the map's surface found within `height` above and below; what it found (the hit's
    /// word), 0 for nothing (the position is left).
    fn snap_to_map(&mut self, position: &mut Vec3, height: f32) -> u32;
    /// `func_800FB338`: the water surface below a point, for a water word: its handle goes to `surface`, its height to `height`;
    /// `false` for none.
    fn surface_below(
        &mut self,
        position: &Vec3,
        water: u32,
        surface: &mut i32,
        height: &mut f32,
    ) -> bool;
    /// `func_800FB350`: the water surface at a point: its handle (0 for none) and its height.
    fn surface_at(&mut self, position: &Vec3, surface: &mut i32, height: &mut f32);
    /// `_fxripple_entrypoint_0`: one ripple of a size at a position (the loader's entry of [`ripple::spawn_ripple`]; the pop hook
    /// calls it through the world).
    fn spawn_ripple(&mut self, size: i32, position: &Vec3);
    /// `func_800E3980`: the camera's position.
    fn camera_position(&mut self) -> Vec3;
    /// The script of the overlay's data that a preset runs.
    fn water_script(&mut self, script: WaterScript) -> ParticleScriptRef;
}

/// What the water presets need of the world.
pub trait WaterBounds: ParticleWorld + WaterServices {}

impl<W> WaterBounds for W where W: ParticleWorld + WaterServices {}

/// Runs a script of the presets at a point on an emitter (`func_800BABB8`): the world's script, the emitter's result.
pub(crate) fn run_script<W: WaterBounds>(
    world: &mut W,
    emitter: EmitterId,
    position: Option<&Vec3>,
    scale: f32,
    script: WaterScript,
) -> EmitterId {
    let script = world.water_script(script);
    world.run_particle_script(emitter, position, None, scale, script)
}

/// F1. The hook of the air bubbles and of the splash: a ripple of size 0 at the point where the particle landed (asked of the
/// world, whose service is [`ripple::spawn_ripple`]).
#[doc(alias = "fxairbub_entrypoint_0")]
#[doc(alias = "fxsplash_entrypoint_0")]
pub fn ripple_where_landed<W: WaterBounds>(world: &mut W, position: &Vec3) {
    world.spawn_ripple(0, position);
}
