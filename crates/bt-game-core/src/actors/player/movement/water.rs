//! The water state (`WaterState`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_ground.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the reset and the four getters of the block (`func_800A0FF0`,
//! `func_800A0E58`, `func_800A0FCC`, `func_800A0FD8`, `func_800A0FE4`); the plan's rest adds the
//! two depths' save and restore (`func_800A106C`, `func_800A1040`), the update (`func_800A10A0`)
//! and the entry splash (`func_800A0E64`). `func_800A0E50` (the block's size) is dropped: the
//! block is a value of the player (D-20).

use crate::actors::framework::world::{EmitterSetting, EngineWorld, ParticleWorld};
use crate::actors::player::effects::PlayerEffectsWorld;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::movement::MovementDataAccess;
use crate::actors::player::{MovementClass, PlayerSlot, PlayersState};
use crate::subsystems::effects::LeafEffects;
use bt_core::math::vec3::Vec3;

/// T2. +0x150.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaterState {
    pub below: u8,
    pub dived: u8,
    pub contact: u8,
    pub surface_offset: f32,
    pub float_depth: f32,
    pub saved_surface_offset: f32,
    pub saved_float_depth: f32,
}

impl WaterState {
    /// Resets the state: in contact, not below, not dived, the two depths 50 and 70, nothing saved
    /// (`func_800A0FF0`; the saved float depth is not touched, nothing reads it while the saved
    /// surface offset is -1).
    #[doc(alias = "func_800A0FF0")]
    pub fn reset(&mut self) {
        self.contact = 1;
        self.below = 0;
        self.dived = 0;
        self.surface_offset = 50.0;
        self.float_depth = 70.0;
        self.saved_surface_offset = -1.0;
    }

    /// How far below the surface the collision holds the player in its mode 3 (`func_800A0E58`).
    #[doc(alias = "func_800A0E58")]
    pub fn float_depth(&self) -> f32 {
        self.float_depth
    }

    /// The collision's stable byte, copied (`func_800A0FCC`).
    #[doc(alias = "func_800A0FCC")]
    pub fn contact(&self) -> u8 {
        self.contact
    }

    /// Below the surface (`func_800A0FD8`).
    #[doc(alias = "func_800A0FD8")]
    pub fn below(&self) -> u8 {
        self.below
    }

    /// Under the water since the player last stood firm (`func_800A0FE4`).
    #[doc(alias = "func_800A0FE4")]
    pub fn dived(&self) -> u8 {
        self.dived
    }
}

impl WaterState {
    /// Gives the surface offset and the float depth back their saved values and empties the slot
    /// (`func_800A1040`; an empty slot is copied as it is, the saved values are plain floats).
    #[doc(alias = "func_800A1040")]
    pub fn pop_depths(&mut self) {
        self.surface_offset = self.saved_surface_offset;
        self.float_depth = self.saved_float_depth;
        self.saved_surface_offset = -1.0;
    }

    /// Saves the surface offset and the float depth and takes new ones (`func_800A106C`).
    #[doc(alias = "func_800A106C")]
    pub fn push_depths(&mut self, surface_offset: f32, float_depth: f32) {
        self.saved_surface_offset = self.surface_offset * 1.0;
        self.saved_float_depth = self.float_depth;
        self.surface_offset = surface_offset;
        self.float_depth = float_depth;
    }
}

/// How far the vertical speed must be below zero for the entry to splash.
const SPLASH_SPEED: f32 = -40.0;
/// How far around the surface a player's height may move before it counts as below or above it.
const HYSTERESIS: f32 = 2.0;
/// The movement classes under which a player that stands firm is not counted as having dived.
const CLASS_RESTING: MovementClass = MovementClass(5);
const CLASS_LANDED: MovementClass = MovementClass(10);

/// What the entry splash asks of the world beyond the effects of 4b: one ripple and the flat
/// splash (D-4b-5: owner 4d L5 `water_presets`, `EffectsWorld::spawn_ripple` and
/// `spawn_flat_splash`, not on main yet).
pub trait WaterEffectsWorld {
    /// `_fxripple_entrypoint_0`. One ripple of a size at a position.
    fn spawn_ripple(&mut self, size: i32, position: &Vec3);
    /// `_fxsplash25d_entrypoint_0`. A flat splash at a position.
    fn spawn_flat_splash(&mut self, position: &Vec3);
}

/// Tracks whether the player is below the water's surface, with a hysteresis of 2 around the surface
/// minus the surface offset; entering it below at a vertical speed under -40 splashes; then the dive
/// flag and the contact byte follow (`func_800A10A0`).
#[doc(alias = "func_800A10A0")]
pub fn update_water<
    W: PlayersState
        + LifecycleWorld
        + EngineWorld
        + PlayerEffectsWorld
        + LeafEffects
        + ParticleWorld
        + WaterEffectsWorld
        + MovementDataAccess,
>(
    world: &mut W,
    player: PlayerSlot,
) {
    let (was_below, below) = {
        let block = world.player(player);
        let surface = block.collision.water_height() - block.water.surface_offset;
        let was_below = block.water.below != 0;
        let limit = if was_below {
            surface + HYSTERESIS
        } else {
            surface - HYSTERESIS
        };
        let below = block.collision.below_water() && block.position.y() < limit;
        (was_below, below)
    };
    world.player_mut(player).water.below = u8::from(below);
    if !was_below && below && world.player(player).physics.vertical_velocity() < SPLASH_SPEED {
        splash(world, player);
    }
    let class = world.movement_class(player);
    let block = world.player_mut(player);
    if block.water.below != 0 {
        block.water.dived = 1;
    } else if block.is_stable() || class == CLASS_LANDED || class == CLASS_RESTING {
        block.water.dived = 0;
    }
    block.water.contact = block.collision.stable();
}

/// The splash of a player that enters the water: the sound at a random pitch, a splash with its
/// ripple, two bursts of its emitter, the flat splash and the air bubbles with their burst
/// (`func_800A0E64`; nothing without water).
#[doc(alias = "func_800A0E64")]
pub fn splash<
    W: PlayersState
        + EngineWorld
        + PlayerEffectsWorld
        + LeafEffects
        + ParticleWorld
        + WaterEffectsWorld
        + MovementDataAccess,
>(
    world: &mut W,
    player: PlayerSlot,
) {
    if !world.player(player).collision.water_found() {
        return;
    }
    let low = world.movement_data().splash_pitch;
    let pitch = world.rng_mut().next_float_in(low, 0.75);
    world.play_sound_plain(player, SPLASH_SOUND, pitch);
    let block = world.player(player);
    let water_y = block.collision.water_height();
    let mut position = block.position.get();
    position.y = water_y;
    let emitter = world.spawn_splash(&position, 35.0);
    world.spawn_ripple(3, &position);
    burst(world, emitter, [-350, 300, -350], [350, 500, 350], 10);
    burst(world, emitter, [-150, 500, -150], [150, 800, 150], 10);
    world.spawn_flat_splash(&position);
    position.y -= 30.0;
    let bubbles = world.spawn_air_bubbles(&position, 20.0, water_y, 1.0);
    burst(world, bubbles, [-60, -250, -60], [60, -150, 60], 8);
}

/// The sound of the splash.
const SPLASH_SOUND: i32 = 0x409;

/// Gives an emitter a box its particles start their velocities in and spawns some (`func_800BA930`,
/// `func_800BA22C`).
fn burst<W: ParticleWorld>(
    world: &mut W,
    emitter: bt_render::particles::manager::EmitterId,
    low: [i16; 3],
    high: [i16; 3],
    count: i32,
) {
    world.configure_emitter(emitter, EmitterSetting::VelocityBox(low, high));
    world.spawn_particles(emitter, count);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_saves_and_pop_restores_the_depths() {
        let mut water = WaterState::default();
        water.reset();
        water.push_depths(10.0, 20.0);
        assert_eq!((water.surface_offset, water.float_depth), (10.0, 20.0));
        assert_eq!(
            (water.saved_surface_offset, water.saved_float_depth),
            (50.0, 70.0)
        );
        water.pop_depths();
        assert_eq!((water.surface_offset, water.float_depth), (50.0, 70.0));
        assert_eq!(water.saved_surface_offset, -1.0);
    }

    #[test]
    fn popping_an_empty_slot_copies_it_as_it_is() {
        let mut water = WaterState::default();
        water.reset();
        water.saved_float_depth = 3.0;
        water.pop_depths();
        assert_eq!((water.surface_offset, water.float_depth), (-1.0, 3.0));
    }
}
