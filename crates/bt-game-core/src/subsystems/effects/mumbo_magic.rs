//! `subsystems::effects::mumbo_magic` (TU `fx/mumbo.c`, overlay `fxmumbo`, and the module of the
//! spell's TUs `su/mumbofx.c` and `ch/jujubagfx.c`; plan `4d/l5/mumbo_magic.md`): the sparkles of
//! Mumbo's spells ([`effect`]), the spell bag's effect actor ([`spell_bag`]) and the one-off
//! preset of sparkles of the shared emitter slot 0xD.

pub mod effect;
pub use effect::MagicEffect;
pub mod spell_bag;
#[cfg(test)]
mod test_world;

use crate::actors::framework::world::{ParticleScriptRef, ParticleWorld};
use bt_core::math::vec3::Vec3;

/// The shared emitter slot of the preset's sparkles.
const SPARKLE_SLOT: u32 = 0xD;

/// The preset's particle script (`D_80800060_fxmumbo`): ROM content, a place in the table the
/// world loads (O14).
pub trait MumboSparkleScript {
    /// The script of the Mumbo sparkles.
    fn mumbo_sparkle_script(&self) -> ParticleScriptRef;
}

/// F23. Spawns Mumbo's magic sparkles, `count` of them, from the shared emitter slot 0xD at a
/// position.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "fxmumbo_entrypoint_0")]
pub fn spawn_magic_sparkles<W: ParticleWorld + MumboSparkleScript>(
    world: &mut W,
    position: &Vec3,
    count: i32,
) {
    let emitter = world.slot_emitter(SPARKLE_SLOT);
    let script = world.mumbo_sparkle_script();
    world.run_particle_script(emitter, Some(position), None, 1.0, script);
    world.spawn_particles(emitter, count);
}
