//! `subsystems::effects::smoke_puff` (TU `fx/dlsmoke.c`, overlay `fxdlsmoke`, wave 4d, unit `l5/water_presets`): the dust and
//! smoke puff of the player's dust, the Bill Drill, the torpedo and the egg.
//!
//! | Original | Rust |
//! |---|---|
//! | `fxdlsmoke_entrypoint_0` | [`spawn_smoke_puff`] |

use crate::actors::framework::world::ParticleWorld;
use crate::subsystems::effects::water::{WaterScript, WaterServices};
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;

/// The shared emitter slot of the puff.
pub const SMOKE_PUFF_SLOT: u32 = 8;

/// F14. One puff at the position, from the shared slot 8, at scale 1.
#[doc(alias = "fxdlsmoke_entrypoint_0")]
pub fn spawn_smoke_puff<W: ParticleWorld + WaterServices>(
    world: &mut W,
    position: &Vec3,
) -> EmitterId {
    let emitter = world.slot_emitter(SMOKE_PUFF_SLOT);
    let script = world.water_script(WaterScript::SmokePuff);
    world.run_particle_script(emitter, Some(position), None, 1.0, script)
}
