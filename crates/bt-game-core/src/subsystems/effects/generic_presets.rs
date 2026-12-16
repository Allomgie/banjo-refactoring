//! `subsystems::effects::generic_presets` (TU `fx/genlist.c`, overlay `fxgenlist`; wave 4d, unit `l5/sparkle_presets`): four getters
//! of generic particle scripts, each the address of a script in the overlay's data (ROM content, named by symbol).
//!
//! | Original | Rust |
//! |---|---|
//! | `fxgenlist_entrypoint_0` | [`pillar_debris_script`] |
//! | `fxgenlist_entrypoint_1` | [`jiggy_script`] |
//! | `fxgenlist_entrypoint_2` | [`explosion_script`] |
//! | `fxgenlist_entrypoint_3` | [`unused_preset_script`] |
//!
//! - **\[D\] The scripts** are resolved by the world ([`GenericPresets::generic_script`]); the Rust names are the callers' (the stone
//!   pillars, the jiggy, the explosives; the fourth has no caller in the game).

use crate::actors::framework::world::ParticleScriptRef;

/// A generic particle script (ROM content of `fxgenlist`, named by symbol).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenericScript {
    /// `D_80800030_fxgenlist`.
    PillarDebris,
    /// `D_8080005C_fxgenlist`.
    Jiggy,
    /// `D_808000A0_fxgenlist`.
    Explosion,
    /// `D_808000D0_fxgenlist`.
    Unused,
}

/// The overlay's data that the getters hand out.
pub trait GenericPresets {
    /// The script of the overlay's data.
    fn generic_script(&mut self, script: GenericScript) -> ParticleScriptRef;
}

/// F11. The stone pillars' debris script.
#[doc(alias = "fxgenlist_entrypoint_0")]
pub fn pillar_debris_script<W: GenericPresets>(world: &mut W) -> ParticleScriptRef {
    world.generic_script(GenericScript::PillarDebris)
}

/// F11. The jiggy's script.
#[doc(alias = "fxgenlist_entrypoint_1")]
pub fn jiggy_script<W: GenericPresets>(world: &mut W) -> ParticleScriptRef {
    world.generic_script(GenericScript::Jiggy)
}

/// F11. The explosives' script.
#[doc(alias = "fxgenlist_entrypoint_2")]
pub fn explosion_script<W: GenericPresets>(world: &mut W) -> ParticleScriptRef {
    world.generic_script(GenericScript::Explosion)
}

/// F11. The fourth script (no caller in the game).
#[doc(alias = "fxgenlist_entrypoint_3")]
pub fn unused_preset_script<W: GenericPresets>(world: &mut W) -> ParticleScriptRef {
    world.generic_script(GenericScript::Unused)
}
