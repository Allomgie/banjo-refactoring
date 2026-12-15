//! `world::mesh_fx::glow` (TUs `id/glow.c` and `id/glowa.c`, wave 4d, unit `l6/light`): the glow, a mesh effect whose brightness
//! bounces between 0.3 and 1.0 at a speed from the effect's local id, and the glow alpha, which does the same with the alpha of
//! a mesh's vertices, from 0 to 1, and pauses for a second between pulses.
//!
//! | Original | Rust |
//! |---|---|
//! | `idglow_entrypoint_0` (kernel over a run of vertices) | `light::scale_colors` (duplicate of `idlight_entrypoint_0`) |
//! | `idglow_entrypoint_1` (release hook, an empty function) | `light::release_nothing` (unit `l6/light`, G7) |
//! | `idglow_entrypoint_2` | [`init_glow`] |
//! | `idglow_entrypoint_3` | [`update_glow`] |
//! | `idglowa_entrypoint_0` (kernel over a run of vertices) | [`scale_alpha`] |
//! | `idglowa_entrypoint_1` | [`GlowAlphaEffect::level`] |
//! | `func_808000E8_idglowa` | `GlowAlphaEffect::enter` (private) |
//! | `idglowa_entrypoint_2` (release hook, an empty function) | `light::release_nothing` (unit `l6/light`, G7) |
//! | `idglowa_entrypoint_3` | [`init_glow_alpha`] |
//! | `idglowa_entrypoint_4` | [`update_glow_alpha`] |
//!
//! # Equivalence decisions
//!
//! - **The glow alpha's phase is a three-valued enum** ([`GlowAlphaPhase`], O2): the word is written only with 0 (the init), 1 and
//!   2; the update tests 1 and 2 and has no other branch, so phase 0 runs the kernel only.
//! - **The step that ends a pulse returns before the kernel** (§7): the level is below zero, is set to zero, the speed turns, the
//!   pause starts and the update ends without running the kernel.
//! - **The alpha kernel's product is converted to an unsigned integer** ([`truncate_to_u32`]: a negative product becomes all
//!   ones) and stored as its low byte; it stops for a product outside the integers (a panic that starts with
//!   [`bt_core::math::float::FLOAT_TRAP`]), with the earlier vertices stored.
//! - **The init's dead store** of `idglowa_entrypoint_3` (the phase 0, which the phase change overwrites at once) is not ported.
//!
//! # Glitch candidates (DEVIATIONS §1)
//!
//! None: the effects read no block beside their own.

use super::registry::LeafKernel;
use super::water::LeafEffectsWorld;
use crate::actors::framework::world::MeshGroupsRef;
use bt_assets::model::N64Vertex;
use bt_core::math::float::truncate_to_u32;
use bt_core::time::countdown_step;

/// The glow's lowest brightness.
const GLOW_MIN: f32 = 0.3;

/// The glow's highest brightness, and the glow alpha's highest level.
const LEVEL_MAX: f32 = 1.0;

/// The level a new glow starts at.
const GLOW_START: f32 = 0.5;

/// The speed's unit: the speed is the local id plus one times this.
const SPEED_UNIT: f32 = 0.01;

/// How long the glow alpha pauses between pulses, in seconds.
const PAUSE_TIME: f32 = 1.0;

/// The data of `id/glow.c` (8 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GlowEffect {
    /// +0: the brightness the kernel scales the colours by, 0.3 to 1.0.
    pub level: f32,
    /// +4: the change of the level per second; its sign turns at each limit.
    pub speed: f32,
}

/// The phase of a glow alpha: the state word, written only with 0 (the init), 1 and 2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum GlowAlphaPhase {
    /// 0: the state of a made effect before its init; the update runs the kernel only.
    #[default]
    Unset = 0,
    /// 1: the level pulses up and down.
    Pulsing = 1,
    /// 2: the pause between two pulses.
    Paused = 2,
}

/// The data of `id/glowa.c` (0x10 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GlowAlphaEffect {
    /// +0.
    pub phase: GlowAlphaPhase,
    /// +4: the alpha factor the kernel scales by, 0 to 1 (other effects read it: boggy's).
    pub level: f32,
    /// +8: the change of the level per second; its sign turns at the top and at the end of a pulse.
    pub speed: f32,
    /// +0xC: the countdown of the pause, in seconds.
    pub pause: f32,
}

/// F2. `idglowa_entrypoint_0`: the kernel for a run of vertices: the alpha of `dst` is `src`'s times the level, converted to an
/// unsigned integer, as a byte; the other fields stay as the destination has them. The level is read once.
///
/// # Panics
///
/// With a message that starts with [`bt_core::math::float::FLOAT_TRAP`] when a product does not fit an integer (the vertices
/// before it are stored); when the runs are of two lengths.
#[doc(alias = "idglowa_entrypoint_0")]
pub fn scale_alpha(level: f32, src: &[N64Vertex], dst: &mut [N64Vertex]) {
    assert_eq!(src.len(), dst.len(), "glow alpha: a run of two lengths");
    for (input, output) in src.iter().zip(dst.iter_mut()) {
        let product = truncate_to_u32(f32::from(input.color[3]) * level);
        output.color[3] = product as u8;
    }
}

/// F8. `idglow_entrypoint_2`: the glow starts at half brightness; its speed is the local id plus one, times 0.01.
#[doc(alias = "idglow_entrypoint_2")]
pub fn init_glow(glow: &mut GlowEffect, local_id: i32) {
    glow.level = GLOW_START;
    glow.speed = (local_id as f32 + 1.0) * SPEED_UNIT;
}

/// F9. `idglow_entrypoint_3`: the frame's update: the level changes by the speed times the frame time; at 1.0 or above it is
/// set to 1.0 and the speed turns, below 0.3 it is set to 0.3 and the speed turns; then the kernel runs over the mesh group.
#[doc(alias = "idglow_entrypoint_3")]
pub fn update_glow<W: LeafEffectsWorld>(
    world: &mut W,
    glow: &mut GlowEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    glow.level += glow.speed * world.frame_time();
    if glow.level >= LEVEL_MAX {
        glow.level = LEVEL_MAX;
        glow.speed = -glow.speed;
    } else if glow.level < GLOW_MIN {
        glow.level = GLOW_MIN;
        glow.speed = -glow.speed;
    }
    world.run_leaf_kernel(groups, mesh, LeafKernel::GlowScale(glow));
}

impl GlowAlphaEffect {
    /// F10. `idglowa_entrypoint_1`: the current level (read by the boggy's effect).
    #[doc(alias = "idglowa_entrypoint_1")]
    #[must_use]
    pub fn level(&self) -> f32 {
        self.level
    }

    /// F11. `func_808000E8_idglowa`: changes the phase; the pause starts at a second when it becomes the pause.
    #[doc(alias = "func_808000E8_idglowa")]
    fn enter(&mut self, phase: GlowAlphaPhase) {
        if phase == GlowAlphaPhase::Paused {
            self.pause = PAUSE_TIME;
        }
        self.phase = phase;
    }
}

/// F12. `idglowa_entrypoint_3`: the glow alpha starts at half level with the speed of the local id plus one, times 0.01, and
/// starts pulsing. The pause is not touched. (The original also stores phase 0 first; the phase change overwrites it at once.)
#[doc(alias = "idglowa_entrypoint_3")]
pub fn init_glow_alpha(glow: &mut GlowAlphaEffect, local_id: i32) {
    glow.level = GLOW_START;
    glow.speed = local_id.wrapping_add(1) as f32 * SPEED_UNIT;
    glow.enter(GlowAlphaPhase::Pulsing);
}

/// F13. `idglowa_entrypoint_4`: the frame's update: while pulsing the level changes by the speed times the frame time; at 1.0 or
/// above it is set to 1.0 and the speed turns, and below zero it is set to 0, the speed turns, the pause starts and the update
/// ends without running the kernel; while paused the pause counts down and, when it runs out, the pulsing starts again; the
/// kernel then runs over the mesh group.
#[doc(alias = "idglowa_entrypoint_4")]
pub fn update_glow_alpha<W: LeafEffectsWorld>(
    world: &mut W,
    glow: &mut GlowAlphaEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let step = world.frame_time();
    if glow.phase == GlowAlphaPhase::Pulsing {
        glow.level += glow.speed * step;
        if glow.level >= LEVEL_MAX {
            glow.level = LEVEL_MAX;
            glow.speed = -glow.speed;
        } else if glow.level < 0.0 {
            glow.level = 0.0;
            glow.speed = -glow.speed;
            glow.enter(GlowAlphaPhase::Paused);
            return;
        }
    }
    if glow.phase == GlowAlphaPhase::Paused && countdown_step(&mut glow.pause, step) {
        glow.enter(GlowAlphaPhase::Pulsing);
    }
    world.run_leaf_kernel(groups, mesh, LeafKernel::GlowAlpha(glow));
}

#[cfg(test)]
mod tests;
