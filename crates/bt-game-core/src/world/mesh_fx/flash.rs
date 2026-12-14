//! `world::mesh_fx::flash` (TUs `id/flash.c`, `id/flasha.c` and `id/flashbaddie.c`; wave 4d, unit `l6/flash`): the lightning. The
//! flash alpha is a timer that idles, then fires a burst of one to four short flashes whose alpha fades in, holds and fades out,
//! and writes that alpha into the alpha bytes of its mesh's vertices. The flash brightens the colours of another mesh by the
//! level of the flash alpha whose mesh id is 100 lower. `id/flashbaddie.c` is the flash with the lookup in the running actor's
//! mesh effects instead of the map's (no caller in the game, decomp dd255b2).
//!
//! | Original | Rust |
//! |---|---|
//! | `idflash_entrypoint_0`, `idflashbaddie_entrypoint_0` (duplicates, kernel over a run of vertices) | [`brighten_colors`] |
//! | `idflash_entrypoint_1` (release hook, an empty function) | `light::release_nothing` (unit `l6/light`, G7) |
//! | `idflasha_entrypoint_2` (release hook, an empty function) | `light::release_nothing` (unit `l6/light`, G7) |
//! | `idflashbaddie_entrypoint_1` (release hook, an empty function) | `light::release_nothing` (unit `l6/light`, G7) |
//! | `idflash_entrypoint_2`, `idflashbaddie_entrypoint_2` (duplicates) | [`init_flash`] |
//! | `idflash_entrypoint_3`, `idflashbaddie_entrypoint_3` (copies that differ in the lookup) | [`update_flash`] with a [`FlashSource`] |
//! | `idflasha_entrypoint_0` (kernel over a run of vertices) | [`set_alpha`] |
//! | `idflasha_entrypoint_1` | [`FlashAlphaEffect::level`] |
//! | `func_80800038_idflasha` | `enter_phase` (private) |
//! | `idflasha_entrypoint_3` | [`init_flash_alpha`] |
//! | `idflasha_entrypoint_4` | [`update_flash_alpha`] |
//!
//! The effects have no original globals of their own. The flash alpha is found in either holder (the map's registry or the
//! running actor's mesh effects) through a [`FlashAlphaRef`], the pointer the original's two lookups return.
//!
//! # Equivalence decisions
//!
//! - **The phase is a two-valued enum** ([`FlashPhase`], O2): the state word is written only by the phase change with the
//!   literals 0 and 1, and the update tests both.
//! - **The update's two phase blocks are two `if`s in sequence** (O7/§7): on the frame the wait ends, the flash's first fade step
//!   runs in the same update. The fade is converted before the phase-1 countdown stores the timer, and after the phase change
//!   stored the new flash; the port keeps that order, so a stop in the conversion leaves the stores the original made by then.
//! - **The conversion of a boost or a fade to an integer stops as the console does** ([`truncate_to_i32`] panics with a message
//!   that starts with [`bt_core::math::float::FLOAT_TRAP`] for a value outside the range, infinite or NaN). The brighten kernel
//!   converts its boost before any store of the run.
//! - **A colour channel is stored as a byte** (`as u8`): a negative boost wraps below zero, a sum of 256 or more is 255.
//! - **The level is stored as 16 bits** (`as i16`) and the burst counter wraps (it never gets near the limit).
//!
//! # Glitch candidates (DEVIATIONS §1)
//!
//! None: the effects read no block beside their own.

use super::MeshEffectSlot;
use super::registry::{LeafKernel, MapEffectIndex};
use super::water::LeafEffectsWorld;
use crate::actors::framework::world::MeshGroupsRef;
use bt_assets::model::N64Vertex;
use bt_core::math::float::truncate_to_i32;
use bt_core::time::countdown_step;

/// The scale from the flash alpha's level (0 to 255) to the flash's brightness (0 to 1).
const LEVEL_SCALE: f32 = 0.003_921_569;

/// How much of its level the flash adds to a colour channel (the boost is the level times this).
const BOOST_PER_LEVEL: f32 = 50.0;

/// The length of a flash's fade in and fade out, in seconds.
const FADE_TIME: f32 = 0.04;

/// The data of `id/flash.c` and `id/flashbaddie.c` (one word).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlashEffect {
    /// +0: the brightness, 0 to 1 in the game (the flash alpha's level over 255).
    pub level: f32,
}

/// Where a flash finds its flash alpha: the one difference of `id/flash.c` and `id/flashbaddie.c`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlashSource {
    /// `id/flash.c`: the map's registry (`idworld_entrypoint_1`, [`FlashWorld::find_map_flash_alpha`]).
    Map,
    /// `id/flashbaddie.c`: the running actor's mesh effects (`func_80106520`, [`FlashWorld::running_flash_alpha`]).
    RunningActor,
}

/// The phase of a flash alpha: the state word, written only by the phase change with the literals 0 and 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum FlashPhase {
    /// 0: waiting for the next flash (the timer counts down the wait).
    #[default]
    Waiting = 0,
    /// 1: flashing (the timer counts down the flash's length).
    Flashing = 1,
}

/// The data of `id/flasha.c` (0x18 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlashAlphaEffect {
    /// +0: the alpha written into the vertices.
    pub level: i16,
    /// +2: the alpha at the flash's top (200 to 255 once a flash has started).
    pub peak: i16,
    /// +4: the flashes of the current burst so far.
    pub flash_count: i32,
    /// +8: the flashes of the burst (1 to 4 once the phase change has drawn it).
    pub burst_size: i32,
    /// +0xC.
    pub phase: FlashPhase,
    /// +0x10: the countdown of the phase, in seconds.
    pub timer: f32,
    /// +0x14: the flash's length, in seconds.
    pub duration: f32,
}

/// A flash alpha in one of its two holders: the pointer the lookups return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlashAlphaRef {
    /// In the map's registry.
    Map(MapEffectIndex),
    /// In the running actor's mesh effects.
    Actor(MeshEffectSlot),
}

/// What the flash effects need of the engine, on top of [`LeafEffectsWorld`] (the frame time, the secondary stream's floats and
/// the run of a kernel over a mesh group, which takes [`LeafKernel::FlashBrighten`] and [`LeafKernel::FlashAlpha`]). Each original
/// call is its own method, so a stub log keeps the lookup and the read apart.
pub trait FlashWorld: LeafEffectsWorld {
    /// An integer from `low` towards `high` from the secondary random stream (`func_800DC214`, `next_secondary_int_in`).
    fn secondary_int_in(&mut self, low: i32, high: i32) -> i32;
    /// The map's flash alpha with a mesh id (`idworld_entrypoint_1`, `MapMeshEffects::find_flash_alpha`).
    fn find_map_flash_alpha(&mut self, mesh: i32) -> Option<MapEffectIndex>;
    /// The running actor's flash alpha with an effect id (`func_80106520`, `MeshFx::running_flash_effect`).
    fn running_flash_alpha(&mut self, id: i32) -> Option<MeshEffectSlot>;
    /// The level of a flash alpha in either holder (`idflasha_entrypoint_1`, [`FlashAlphaEffect::level`]).
    fn flash_alpha_level(&mut self, at: FlashAlphaRef) -> i32;
}

/// F1. `idflash_entrypoint_0`, `idflashbaddie_entrypoint_0` (duplicates): the kernel for a run of vertices: each colour channel of
/// `dst` is `src`'s plus the level times 50 (converted to an integer once, before any store), 255 where the sum is 256 or more.
///
/// # Panics
///
/// With a message that starts with [`bt_core::math::float::FLOAT_TRAP`] when the boost does not fit an integer (before any
/// store); when the runs are of two lengths.
#[doc(alias = "idflash_entrypoint_0")]
#[doc(alias = "idflashbaddie_entrypoint_0")]
pub fn brighten_colors(level: f32, src: &[N64Vertex], dst: &mut [N64Vertex]) {
    assert_eq!(src.len(), dst.len(), "flash: a run of two lengths");
    let boost = truncate_to_i32(level * BOOST_PER_LEVEL);
    for (input, output) in src.iter().zip(dst.iter_mut()) {
        for channel in 0..3 {
            let sum = i32::from(input.color[channel]).wrapping_add(boost);
            output.color[channel] = if sum >= 256 { 255 } else { sum as u8 };
        }
    }
}

/// F2. `idflash_entrypoint_2`, `idflashbaddie_entrypoint_2` (duplicates): the flash starts dark.
#[doc(alias = "idflash_entrypoint_2")]
#[doc(alias = "idflashbaddie_entrypoint_2")]
pub fn init_flash(flash: &mut FlashEffect) {
    flash.level = 0.0;
}

/// F3. `idflash_entrypoint_3`, `idflashbaddie_entrypoint_3` (copies that differ in the lookup, `source`): the frame's update: the
/// level is the level of the flash alpha with the mesh id 100 lower (over 255; 0 when there is none), then the kernel runs over
/// the mesh group. No caller in the game for [`FlashSource::RunningActor`] (decomp dd255b2).
#[doc(alias = "idflash_entrypoint_3")]
#[doc(alias = "idflashbaddie_entrypoint_3")]
pub fn update_flash<W: FlashWorld>(
    world: &mut W,
    flash: &mut FlashEffect,
    source: FlashSource,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let wanted = i32::from(mesh) - 100;
    let found = match source {
        FlashSource::Map => world.find_map_flash_alpha(wanted).map(FlashAlphaRef::Map),
        FlashSource::RunningActor => world.running_flash_alpha(wanted).map(FlashAlphaRef::Actor),
    };
    flash.level = match found {
        Some(at) => world.flash_alpha_level(at) as f32 * LEVEL_SCALE,
        None => 0.0,
    };
    world.run_leaf_kernel(groups, mesh, LeafKernel::FlashBrighten(flash, source));
}

/// F4. `idflasha_entrypoint_0`: the kernel for a run of vertices: the alpha byte of every vertex of `dst` is the low byte of the
/// level (the source run is not read; the other fields stay as the destination has them).
#[doc(alias = "idflasha_entrypoint_0")]
pub fn set_alpha(level: i16, dst: &mut [N64Vertex]) {
    for output in dst.iter_mut() {
        output.color[3] = level as u8;
    }
}

impl FlashAlphaEffect {
    /// F5. `idflasha_entrypoint_1`: the current level, sign-extended.
    #[doc(alias = "idflasha_entrypoint_1")]
    #[must_use]
    pub fn level(&self) -> i32 {
        i32::from(self.level)
    }
}

/// F6. `idflasha_entrypoint_3`: starts the flash alpha: no flashes yet, then the phase change to waiting draws a new burst and its
/// first wait. The peak and the length are not touched. The original also stores the level 0, a burst size of 2 and the phase
/// waiting first; the phase change stores all three again (the counter 0 sends it to the new-burst branch) before anything reads
/// them, so the port does not store them twice.
#[doc(alias = "idflasha_entrypoint_3")]
pub fn init_flash_alpha<W: FlashWorld>(world: &mut W, flash: &mut FlashAlphaEffect) {
    flash.flash_count = 0;
    enter_phase(world, flash, FlashPhase::Waiting);
}

/// F7. `func_80800038_idflasha` (K&R): changes the phase. A flash starts (the level 0, a peak and a length drawn, the counter
/// raised) or the next wait is set (within a burst a short one, otherwise a new burst's size and a long wait). The draws are in
/// the original's order.
#[doc(alias = "func_80800038_idflasha")]
fn enter_phase<W: FlashWorld>(world: &mut W, flash: &mut FlashAlphaEffect, phase: FlashPhase) {
    match phase {
        FlashPhase::Flashing => {
            flash.level = 0;
            flash.peak = world.secondary_int_in(200, 255) as i16;
            flash.flash_count = flash.flash_count.wrapping_add(1);
            let length = world.secondary_float_in(0.08, 0.12);
            flash.timer = length;
            flash.duration = length;
        }
        FlashPhase::Waiting => {
            flash.level = 0;
            if flash.flash_count > 0 && flash.flash_count < flash.burst_size {
                flash.timer = world.secondary_float_in(0.1, 0.2);
            } else {
                flash.flash_count = 0;
                flash.burst_size = world.secondary_int_in(1, 4);
                flash.timer = world.secondary_float_in(4.0, 6.0);
            }
        }
    }
    flash.phase = phase;
}

/// F8. `idflasha_entrypoint_4`: the frame's update: the wait counts down and starts a flash; while flashing the level fades in
/// over the first 0.04 s, holds the peak, and fades out over the last 0.04 s, and the length counts down and ends the flash;
/// then the kernel runs over the mesh group. The two phase blocks run one after the other in the same update.
///
/// # Panics
///
/// With a message that starts with [`bt_core::math::float::FLOAT_TRAP`] when a fade does not fit an integer (the stores the
/// phase change made before stand).
#[doc(alias = "idflasha_entrypoint_4")]
pub fn update_flash_alpha<W: FlashWorld>(
    world: &mut W,
    flash: &mut FlashAlphaEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let step = world.frame_time();
    if flash.phase == FlashPhase::Waiting && countdown_step(&mut flash.timer, step) {
        enter_phase(world, flash, FlashPhase::Flashing);
    }
    if flash.phase == FlashPhase::Flashing {
        let peak = f32::from(flash.peak);
        flash.level = if flash.timer <= FADE_TIME {
            truncate_to_i32(peak * (flash.timer / FADE_TIME)) as i16
        } else if flash.timer < flash.duration - FADE_TIME {
            flash.peak
        } else {
            truncate_to_i32(peak * ((flash.duration - flash.timer) / FADE_TIME)) as i16
        };
        if countdown_step(&mut flash.timer, step) {
            enter_phase(world, flash, FlashPhase::Waiting);
        }
    }
    world.run_leaf_kernel(groups, mesh, LeafKernel::FlashAlpha(flash));
}

#[cfg(test)]
mod tests;
