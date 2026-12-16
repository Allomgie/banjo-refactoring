//! `subsystems::effects::egg_effects` (TU `fx/egg.c`, overlay `fxegg`; wave 4d, unit `l5/sparkle_presets`): the egg effects, a
//! burst per egg kind and the trails of the eggs (sprites, shared slots, velocity).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_fxegg` | [`burst_row`] |
//! | `fxegg_entrypoint_0` | [`spawn_egg_burst`] |
//! | `func_8080009C_fxegg` | [`burst_emitter`] |
//! | `func_808000F8_fxegg` | [`trail_on`] |
//! | `fxegg_entrypoint_1`, `_2`, `_4` | [`spawn_egg_trail_slot12`], [`spawn_egg_trail_slot11`], [`spawn_clockwork_egg_trail`] |
//! | `func_808001CC_fxegg` | [`flame_on`] |
//! | `fxegg_entrypoint_3` | [`spawn_fire_egg_flame`] |
//! | `fxegg_entrypoint_5` | [`spawn_egg_smoke`] |
//! | `fxegg_entrypoint_6` | [`spawn_golden_egg_trail`] |
//! | `func_80800410_fxegg` | [`moving_trail_on`] |
//! | `fxegg_entrypoint_7`, `_8` | [`spawn_moving_egg_trail_slot11`], [`spawn_moving_egg_trail_slot12`] |
//!
//! The effects are free functions over [`EggBounds`]: [`ParticleWorld`] for the emitters and its setters ([`EmitterSetting`]) and
//! the narrow [`EggServices`] for the ROM content (the burst table, the scripts) and the one setter [`ParticleWorld`] lacks.
//!
//! # Equivalence decisions
//!
//! - **\[D\] The burst table** is ROM content: [`EggServices::burst_row`] reads row `index`; the table ends with a row of kind 0.
//! - **\[G\] A table without kind 1** keeps the original's search looping for ever; [`burst_row`] panics "egg burst table lacks kind 1"
//!   after the second search.
//! - **\[D\] Results.** The burst returns nothing; the trails and flames return the emitter of their shared slot (the original's
//!   result), not the script call's.
//! - **\[D\] The smoke** is [`spawn_smoke_puff`] of the water presets (the original's `_fxdlsmoke_entrypoint_0`), whose services the
//!   bounds include.
//! - **The velocity's conversions** go through `truncate_to_i32` (a velocity too large for an `i32` stops the console: a panic of
//!   `bt_core`) and then `as i16`, the narrowing the original's `(s16)` does.

use crate::actors::framework::world::{EmitterSetting, ParticleScriptRef, ParticleWorld};
use crate::subsystems::effects::smoke_puff::spawn_smoke_puff;
use crate::subsystems::effects::water::WaterServices;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{Vec3, scale_into};
use bt_render::particles::manager::EmitterId;

/// A row of the burst table (`EggEffectRecord`): the egg kind, the burst's sprite and its shared slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EggBurstRow {
    /// The egg kind; 0 ends the table.
    pub kind: i16,
    /// The sprite.
    pub sprite: i16,
    /// The shared emitter slot.
    pub slot: i16,
}

/// A particle script of the egg effects (ROM content of `fxegg`, named by symbol).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EggScript {
    /// `D_80800574_fxegg`: the burst.
    Burst,
    /// `D_808005B0_fxegg`: the trail.
    Trail,
    /// `D_808005D8_fxegg`: the fire egg's flame.
    Flame,
    /// `D_80800614_fxegg`: the smoke's.
    Smoke,
    /// `D_80800630_fxegg`: the golden egg's trail.
    GoldenTrail,
    /// `D_80800658_fxegg`: the trail that moves with a velocity.
    MovingTrail,
}

/// The shared slot of the normal egg's first trail.
pub const TRAIL_SLOT_12: u32 = 0xC;
/// The shared slot of the normal egg's second trail.
pub const TRAIL_SLOT_11: u32 = 0xB;
/// The shared slot of the fire egg's flame.
pub const FLAME_SLOT: u32 = 0x13;
/// The shared slot of the clockwork egg's trail.
pub const CLOCKWORK_SLOT: u32 = 0x21;
/// The shared slot of the golden egg's trail.
pub const GOLDEN_SLOT: u32 = 0x17;
/// The sprite of the trail of slot 0xC.
pub const TRAIL_SPRITE_12: u16 = 0x9E5;
/// The sprite of the trail of slot 0xB.
pub const TRAIL_SPRITE_11: u16 = 0x9E0;
/// The clockwork egg's trail sprite.
pub const CLOCKWORK_SPRITE: u16 = 0x9E4;
/// The golden egg's trail sprite.
pub const GOLDEN_SPRITE: u16 = 0x9E2;
/// How many particles a burst spawns.
const BURST_PARTICLES: i32 = 5;
/// The share of the velocity the smoke takes on.
const SMOKE_VELOCITY_SHARE: f32 = 0.15;
/// The lift of the smoke's slowest particles' velocity.
const SMOKE_LIFT_MIN: f32 = 60.0;
/// The lift of the smoke's fastest particles' velocity.
const SMOKE_LIFT_MAX: f32 = 100.0;

/// What the egg effects ask of the world beyond [`ParticleWorld`], one method per original callee that the oracle replaces by a
/// stub.
pub trait EggServices: Sized {
    /// Row `index` of the burst table `D_80800550_fxegg` (ends with a row of kind 0).
    fn burst_row(&mut self, index: usize) -> EggBurstRow;
    /// `func_800BA670`: sets the emitter's asset and, if it differs, its asset type only.
    fn set_emitter_asset_type_from(&mut self, emitter: EmitterId, sprite: u16);
    /// The script of the overlay's data.
    fn egg_script(&mut self, script: EggScript) -> ParticleScriptRef;
}

/// What the egg effects need of the world.
pub trait EggBounds: ParticleWorld + EggServices + WaterServices {}

impl<W> EggBounds for W where W: ParticleWorld + EggServices + WaterServices {}

/// Runs a script of the egg effects at a point on an emitter (`func_800BABB8`).
fn run_script<W: EggBounds>(
    world: &mut W,
    emitter: EmitterId,
    position: &Vec3,
    point: Option<&Vec3>,
    scale: f32,
    script: EggScript,
) -> EmitterId {
    let script = world.egg_script(script);
    world.run_particle_script(emitter, Some(position), point, scale, script)
}

/// The velocity as the six shorts the original's `(s16)` casts make (`min` and `max` the same).
fn velocity_shorts(velocity: &Vec3) -> [i16; 3] {
    let x = truncate_to_i32(velocity.x);
    let y = truncate_to_i32(velocity.y);
    let z = truncate_to_i32(velocity.z);
    [x as i16, y as i16, z as i16]
}

/// F12. The row of the burst table for a kind; kind 1's row for a kind the table lacks.
///
/// # Panics
///
/// "egg burst table lacks kind 1" if the table has no row of kind 1 either (the original searches for ever).
#[doc(alias = "func_80800000_fxegg")]
pub fn burst_row<W: EggBounds>(world: &mut W, kind: i32) -> EggBurstRow {
    for wanted in [kind, 1] {
        let mut index = 0;
        loop {
            let row = world.burst_row(index);
            if row.kind == 0 {
                break;
            }
            if i32::from(row.kind) == wanted {
                return row;
            }
            index += 1;
        }
    }
    panic!("egg burst table lacks kind 1");
}

/// F13. The burst of an egg of a kind: the row's sprite on the row's slot, the script run at the position, the emitter's origin
/// the position and five particles.
#[doc(alias = "fxegg_entrypoint_0")]
pub fn spawn_egg_burst<W: EggBounds>(world: &mut W, kind: i32, position: &Vec3, scale: f32) {
    let row = burst_row(world, kind);
    let emitter = burst_emitter(world, row.sprite, row.slot, position, scale);
    world.configure_emitter(emitter, EmitterSetting::Origin(*position));
    world.spawn_particles(emitter, BURST_PARTICLES);
}

/// F14. The emitter of a slot gets the sprite's asset type and runs the burst script at the position, to the position; the result
/// of the script call.
#[doc(alias = "func_8080009C_fxegg")]
pub fn burst_emitter<W: EggBounds>(
    world: &mut W,
    sprite: i16,
    slot: i16,
    position: &Vec3,
    scale: f32,
) -> EmitterId {
    let emitter = world.slot_emitter(i32::from(slot) as u32);
    world.set_emitter_asset_type_from(emitter, sprite as u16);
    run_script(
        world,
        emitter,
        position,
        Some(position),
        scale,
        EggScript::Burst,
    )
}

/// F15. The emitter draws the sprite and runs the trail script at the position.
#[doc(alias = "func_808000F8_fxegg")]
pub fn trail_on<W: EggBounds>(
    world: &mut W,
    emitter: EmitterId,
    position: &Vec3,
    sprite: u16,
    scale: f32,
) {
    world.set_emitter_asset(emitter, sprite);
    run_script(world, emitter, position, None, scale, EggScript::Trail);
}

/// F16. The trail of the normal and the ice egg on slot 0xC; the slot's emitter.
#[doc(alias = "fxegg_entrypoint_1")]
pub fn spawn_egg_trail_slot12<W: EggBounds>(
    world: &mut W,
    position: &Vec3,
    scale: f32,
) -> EmitterId {
    let emitter = world.slot_emitter(TRAIL_SLOT_12);
    trail_on(world, emitter, position, TRAIL_SPRITE_12, scale);
    emitter
}

/// F16. The trail of the normal and the ice egg on slot 0xB; the slot's emitter.
#[doc(alias = "fxegg_entrypoint_2")]
pub fn spawn_egg_trail_slot11<W: EggBounds>(
    world: &mut W,
    position: &Vec3,
    scale: f32,
) -> EmitterId {
    let emitter = world.slot_emitter(TRAIL_SLOT_11);
    trail_on(world, emitter, position, TRAIL_SPRITE_11, scale);
    emitter
}

/// F16. The clockwork egg's trail on slot 0x21; the slot's emitter.
#[doc(alias = "fxegg_entrypoint_4")]
pub fn spawn_clockwork_egg_trail<W: EggBounds>(
    world: &mut W,
    position: &Vec3,
    scale: f32,
) -> EmitterId {
    let emitter = world.slot_emitter(CLOCKWORK_SLOT);
    trail_on(world, emitter, position, CLOCKWORK_SPRITE, scale);
    emitter
}

/// F17. The flame script run at the position on the emitter.
#[doc(alias = "func_808001CC_fxegg")]
pub fn flame_on<W: EggBounds>(world: &mut W, emitter: EmitterId, position: &Vec3, scale: f32) {
    run_script(world, emitter, position, None, scale, EggScript::Flame);
}

/// F18. The fire egg's flame on slot 0x13; the slot's emitter.
#[doc(alias = "fxegg_entrypoint_3")]
pub fn spawn_fire_egg_flame<W: EggBounds>(world: &mut W, position: &Vec3, scale: f32) -> EmitterId {
    let emitter = world.slot_emitter(FLAME_SLOT);
    flame_on(world, emitter, position, scale);
    emitter
}

/// F19. A smoke puff that takes on part of a velocity: after the puff of the water presets at the position, a velocity (0.15 of
/// the given one, through [`truncate_to_i32`], as `i16`) as a box from the velocity with 60 added to its height to the velocity
/// with 100 added; the smoke script at the position, to the position; the puff's emitter. Without a velocity the box is left.
///
/// # Panics
///
/// If a component of the velocity does not fit an `i32` (the console's trap).
#[doc(alias = "fxegg_entrypoint_5")]
pub fn spawn_egg_smoke<W: EggBounds>(
    world: &mut W,
    position: &Vec3,
    velocity: Option<&Vec3>,
    scale: f32,
) -> EmitterId {
    let emitter = spawn_smoke_puff(world, position);
    if let Some(velocity) = velocity {
        let mut share = Vec3::ZERO;
        scale_into(&mut share, velocity, SMOKE_VELOCITY_SHARE);
        let x = truncate_to_i32(share.x) as i16;
        let y_low = truncate_to_i32(share.y + SMOKE_LIFT_MIN) as i16;
        let z = truncate_to_i32(share.z) as i16;
        let y_high = truncate_to_i32(share.y + SMOKE_LIFT_MAX) as i16;
        world.configure_emitter(
            emitter,
            EmitterSetting::VelocityBox([x, y_low, z], [x, y_high, z]),
        );
    }
    run_script(
        world,
        emitter,
        position,
        Some(position),
        scale,
        EggScript::Smoke,
    );
    emitter
}

/// F20. The golden egg's trail on slot 0x17: the velocity as a box, the golden sprite, the golden script at the position; the
/// slot's emitter.
///
/// # Panics
///
/// If a component of the velocity does not fit an `i32` (the console's trap).
#[doc(alias = "fxegg_entrypoint_6")]
pub fn spawn_golden_egg_trail<W: EggBounds>(
    world: &mut W,
    position: &Vec3,
    scale: f32,
    velocity: &Vec3,
) -> EmitterId {
    let emitter = world.slot_emitter(GOLDEN_SLOT);
    let shorts = velocity_shorts(velocity);
    world.configure_emitter(emitter, EmitterSetting::VelocityBox(shorts, shorts));
    world.set_emitter_asset(emitter, GOLDEN_SPRITE);
    run_script(
        world,
        emitter,
        position,
        None,
        scale,
        EggScript::GoldenTrail,
    );
    emitter
}

/// F21. The trail with a velocity: the velocity as a box, the sprite, the moving trail script at the position.
///
/// # Panics
///
/// If a component of the velocity does not fit an `i32` (the console's trap).
#[doc(alias = "func_80800410_fxegg")]
pub fn moving_trail_on<W: EggBounds>(
    world: &mut W,
    emitter: EmitterId,
    position: &Vec3,
    velocity: &Vec3,
    sprite: u16,
    scale: f32,
) {
    let shorts = velocity_shorts(velocity);
    world.configure_emitter(emitter, EmitterSetting::VelocityBox(shorts, shorts));
    world.set_emitter_asset(emitter, sprite);
    run_script(
        world,
        emitter,
        position,
        None,
        scale,
        EggScript::MovingTrail,
    );
}

/// F22. The normal egg's moving trail on slot 0xB.
#[doc(alias = "fxegg_entrypoint_7")]
pub fn spawn_moving_egg_trail_slot11<W: EggBounds>(
    world: &mut W,
    position: &Vec3,
    velocity: &Vec3,
    scale: f32,
) {
    let emitter = world.slot_emitter(TRAIL_SLOT_11);
    moving_trail_on(world, emitter, position, velocity, TRAIL_SPRITE_11, scale);
}

/// F22. The normal egg's moving trail on slot 0xC.
#[doc(alias = "fxegg_entrypoint_8")]
pub fn spawn_moving_egg_trail_slot12<W: EggBounds>(
    world: &mut W,
    position: &Vec3,
    velocity: &Vec3,
    scale: f32,
) {
    let emitter = world.slot_emitter(TRAIL_SLOT_12);
    moving_trail_on(world, emitter, position, velocity, TRAIL_SPRITE_12, scale);
}

#[cfg(test)]
#[path = "egg_effects_tests.rs"]
mod tests;
