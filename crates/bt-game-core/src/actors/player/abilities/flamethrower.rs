//! The flamethrower and its beam (`Flamethrower`, `FlameBeam`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g6/shoes.md` fills it in
//! its own step (nothing is ported here yet).

use bt_audio::sfx::SourceId;
use bt_core::math::vec3::Vec3;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

/// U2 T5. +0x88 (0x10 bytes).
#[derive(Default)]
pub struct Flamethrower {
    pub ray: Option<FlameRaySource>,
    pub length: f32,
    pub target: f32,
    pub mode: FlameMode,
}

/// U2 T4. +0x84 (0x28 bytes).
#[derive(Default)]
pub struct FlameBeam {
    pub origin: Vec3,
    pub direction: Vec3,
    pub length: f32,
    pub emitter: EmitterId,
    pub sound: SourceId,
    pub light: Option<LightId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum FlameMode {
    #[default]
    Off = 0,
    Ready = 1,
    Firing = 2,
    Stopping = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlameRaySource {
    Pair,
    Kazooie,
}
