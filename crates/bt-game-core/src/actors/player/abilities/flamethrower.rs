//! The flamethrower and its beam (`Flamethrower`, `FlameBeam`).
//!
//! Ports `overlays/ba/flamethrower.c` (the controller: off, ready, firing, stopping) and
//! `overlays/ba/flameline.c` (the beam it feeds: its particles, light, looping sound and the
//! three area hits along it). Plan `4c/g6/shoes.md` F28 to F33.
//!
//! - The ray source: the original stores the address of one of two states' ray functions and
//!   calls it unchecked; the port stores [`FlameRaySource`] and asks [`FlameWorld::flame_ray`]
//!   (4d's states answer it). A flamethrower without a source panics
//!   ("flamethrower: no ray source", glitch candidate N-1).
//! - The ROM tables of the beam (its two particle records, the sound script and the two light
//!   colours) stay behind [`FlameWorld`]: the world picks the table of a [`FlameScript`] and the
//!   colour of a frame's parity; no table is in the repository.
//! - Every call of the lower crates is a method of the narrow trait [`FlameWorld`], one per
//!   callee of the original (the oracle's world logs them as the stubs of the original).

use crate::actors::player::{PlayerSlot, PlayersState};
use bt_audio::sfx::SourceId;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::lerp;
use bt_core::math::scalar::{approach, remap_clamped};
use bt_core::math::vec3::{Vec3, add_assign, normalize, scale_into};
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

/// The beam's ROM tables, by reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlameScript {
    /// `D_808006F0_baflameline`: the burst's sprite.
    Burst,
    /// `D_80800738_baflameline`: the beam's sprite.
    Sprite,
}

/// What the flamethrower and its beam ask of the world, one method per callee of the original
/// (no wide trait of the game carries them: the lights, the emitters' setters and the ray of 4d's
/// states are the lower crates' and 4d's; the world implements the trait). The overlay's ROM
/// tables stay behind it: the world picks the table of a [`FlameScript`] and the light's colour
/// of a parity.
pub trait FlameWorld: PlayersState {
    /// `func_800B53A4`. A new emitter with room for `capacity` particles.
    fn flame_add_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800B5534`. The emitter stays when it has run out.
    fn flame_keep_emitter(&mut self, emitter: EmitterId);
    /// `func_800B5450`. Frees an emitter.
    fn flame_free_emitter(&mut self, emitter: EmitterId);
    /// `func_800BA77C(emitter, 0, 0, rotation)`. Sets the rotation of a new particle.
    fn flame_set_particle_rotation(&mut self, emitter: EmitterId, rotation: i16);
    /// `func_800BA930`. Makes the velocity a box between two vectors.
    fn flame_set_velocity_box(&mut self, emitter: EmitterId, min: [i16; 3], max: [i16; 3]);
    /// `func_800BABB8(emitter, position, 0, 1.0, record)`. Runs a script at a point.
    fn flame_run_script(&mut self, emitter: EmitterId, position: &Vec3, script: FlameScript);
    /// `func_800BF8E4` > 0. Whether the map has lights.
    fn flame_lights_in_map(&mut self) -> bool;
    /// `func_800C8A98`. A new point light.
    fn flame_new_light(&mut self) -> LightId;
    /// `func_800C8F64`. Sets the flags of a light.
    fn flame_set_light_flags(&mut self, light: LightId, flags: i32);
    /// `func_800C8FE0`. Switches a light on (1) or off (0).
    fn flame_set_light_lit(&mut self, light: LightId, lit: i32);
    /// `func_800C8CB8`. Puts a light at a point.
    fn flame_place_light(&mut self, light: LightId, position: &Vec3);
    /// `func_800C8E54`. Sets the two radii of a light.
    fn flame_size_light(&mut self, light: LightId, inner: f32, outer: f32);
    /// `func_800C8E84(light, table + parity * 12)`. Colours a light with the colour of a parity
    /// of the frame.
    fn flame_colour_light(&mut self, light: LightId, parity: i32);
    /// `func_800C8B84`. Frees a light.
    fn flame_free_light(&mut self, light: LightId);
    /// `func_800C4350(0, 0, D_80800784_baflameline)`. Starts the looping sound on a new source.
    fn flame_start_sound(&mut self) -> SourceId;
    /// `func_800C2FDC`. Ends a sound source.
    fn flame_finish_source(&mut self, source: SourceId);
    /// `func_800C3058`. Sets a source's volume.
    fn flame_set_source_volume(&mut self, source: SourceId, volume: i32);
    /// `func_800C35E8`. Sets a source's position.
    fn flame_set_source_position(&mut self, source: SourceId, position: &Vec3);
    /// `func_800C3BDC`. Plays a source.
    fn flame_play_source(&mut self, source: SourceId);
    /// `func_800DC178`. A random float between two bounds.
    fn flame_random(&mut self, low: f32, high: f32) -> f32;
    /// `func_8001210C(1)`. The frame counter's lowest bit.
    fn flame_frame_parity(&mut self) -> i32;
    /// The ray function of a source (4d's states): the origin and the direction.
    fn flame_ray(&mut self, player: PlayerSlot, source: FlameRaySource) -> (Vec3, Vec3);
    /// `func_8008EEC4`. The player's area hit at a point.
    fn flame_area_hit(&mut self, player: PlayerSlot, point: &Vec3, radius: f32, kind: u16);
}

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

impl FlameBeam {
    /// Sets where the beam starts.
    #[doc(alias = "baflameline_entrypoint_4")]
    pub fn set_origin(&mut self, origin: &Vec3) {
        self.origin = *origin;
    }

    /// Sets the beam's direction; the vector is normalised (the original copies from the
    /// caller's second argument).
    #[doc(alias = "baflameline_entrypoint_5")]
    pub fn set_direction(&mut self, direction: &Vec3) {
        self.direction = *direction;
        normalize(&mut self.direction);
    }

    /// Sets the beam's length.
    #[doc(alias = "baflameline_entrypoint_6")]
    pub fn set_length(&mut self, length: f32) {
        self.length = length;
    }
}

/// The ray's one step: how far the length goes toward its target in a frame.
const LENGTH_STEP: f32 = 20.0;
/// The seven sprites of a burst, the angle's range of a sprite's rotation and the area hits
/// along the beam (`baflameline_entrypoint_1` and `_7`).
const BURST_SPRITES: i32 = 7;
const ROTATION_MAX: f32 = 359.0;
const AREA_HITS: i32 = 3;
const AREA_RADIUS: f32 = 45.0;
const AREA_KIND: u16 = 0x26D;

/// The end of the beam: the origin plus the direction scaled by the length.
fn beam_end(beam: &FlameBeam) -> Vec3 {
    let mut end = Vec3::default();
    scale_into(&mut end, &beam.direction, beam.length);
    add_assign(&mut end, &beam.origin);
    end
}

/// A random rotation for a sprite: a float below 359, as the halfword the emitter stores.
fn random_rotation<W: FlameWorld>(world: &mut W) -> i16 {
    let draw = world.flame_random(0.0, ROTATION_MAX);
    halfword(truncate_to_i32(draw))
}

/// The low halfword of a word, as the emitter's halfword stores take it.
fn halfword(value: i32) -> i16 {
    value as i16
}

/// A burst of seven flame sprites along the beam (`baflameline_entrypoint_1`), each at a
/// fraction of 0.2 to 1 along it with a random rotation: one draw per sprite, in order.
#[doc(alias = "baflameline_entrypoint_1")]
pub fn flame_burst<W: FlameWorld>(world: &mut W, player: PlayerSlot) {
    let emitter = world.flame_add_emitter(0xE);
    let beam = &world.player(player).flame_beam;
    let (origin, end) = (beam.origin, beam_end(beam));
    for i in 0..BURST_SPRITES {
        let fraction = remap_clamped((i as f32 + 0.5) / 7.0, 0.0, 1.0, 0.2, 1.0);
        let mut position = Vec3::default();
        lerp(&mut position, &origin, &end, fraction);
        let rotation = random_rotation(world);
        world.flame_set_particle_rotation(emitter, rotation);
        world.flame_run_script(emitter, &position, FlameScript::Burst);
    }
}

/// One flame sprite at a point (`func_80800184_baflameline`): a random rotation and a velocity
/// along the beam, the length over 0.3, dropping by a tenth of that.
#[doc(alias = "func_80800184_baflameline")]
pub fn flame_sprite<W: FlameWorld>(world: &mut W, player: PlayerSlot, at: &Vec3) {
    let beam = &world.player(player).flame_beam;
    let (emitter, direction, length) = (beam.emitter, beam.direction, beam.length);
    let mut velocity = Vec3::default();
    scale_into(&mut velocity, &direction, length / 0.3);
    velocity.y -= (length / 0.3) * 0.1;
    let rotation = random_rotation(world);
    world.flame_set_particle_rotation(emitter, rotation);
    let component = [
        truncate_to_i32(velocity.x) as i16,
        truncate_to_i32(velocity.y) as i16,
        truncate_to_i32(velocity.z) as i16,
    ];
    world.flame_set_velocity_box(emitter, component, component);
    world.flame_run_script(emitter, at, FlameScript::Sprite);
}

/// Releases the beam's sound, light and emitter (`baflameline_entrypoint_2`).
#[doc(alias = "baflameline_entrypoint_2")]
pub fn free_beam<W: FlameWorld>(world: &mut W, player: PlayerSlot) {
    let beam = &world.player(player).flame_beam;
    let (sound, light, emitter) = (beam.sound, beam.light, beam.emitter);
    world.flame_finish_source(sound);
    if let Some(light) = light {
        world.flame_free_light(light);
        world.player_mut(player).flame_beam.light = None;
    }
    world.flame_free_emitter(emitter);
}

/// Sets the beam up (`baflameline_entrypoint_3`; the original is called without arguments by
/// its one caller, the player is in the register): origin and direction zero, length 1, a new
/// emitter that stays, a light only when the map has lights, and the looping sound.
#[doc(alias = "baflameline_entrypoint_3")]
pub fn set_up_beam<W: FlameWorld>(world: &mut W, player: PlayerSlot) {
    let beam = &mut world.player_mut(player).flame_beam;
    beam.origin = Vec3::default();
    beam.direction = Vec3::default();
    beam.length = 1.0;
    let emitter = world.flame_add_emitter(0x28);
    world.player_mut(player).flame_beam.emitter = emitter;
    world.flame_keep_emitter(emitter);
    let light = if world.flame_lights_in_map() {
        let light = world.flame_new_light();
        world.flame_set_light_flags(light, 0xB);
        world.flame_set_light_lit(light, 0);
        Some(light)
    } else {
        None
    };
    world.player_mut(player).flame_beam.light = light;
    let sound = world.flame_start_sound();
    world.player_mut(player).flame_beam.sound = sound;
}

/// The beam's frame (`baflameline_entrypoint_7`): without length only the light goes off; else
/// the sound's volume and place, the light placed mid-beam with its size and the colour of the
/// frame's parity, four sprites at random fractions of the first tenth (two pairs, four draws)
/// and three area hits along the beam.
#[doc(alias = "baflameline_entrypoint_7")]
pub fn update_beam<W: FlameWorld>(world: &mut W, player: PlayerSlot) {
    let beam = &world.player(player).flame_beam;
    if beam.length == 0.0 {
        if let Some(light) = beam.light {
            world.flame_set_light_lit(light, 0);
        }
        return;
    }
    let (origin, length, sound, light) = (beam.origin, beam.length, beam.sound, beam.light);
    let end = beam_end(beam);
    let volume = truncate_to_i32(remap_clamped(length, 0.0, 300.0, 5000.0, 32000.0));
    world.flame_set_source_volume(sound, volume);
    world.flame_set_source_position(sound, &end);
    world.flame_play_source(sound);
    if let Some(light) = light {
        let radius = length * 0.5;
        let mut middle = Vec3::default();
        lerp(&mut middle, &origin, &end, 0.5);
        world.flame_set_light_lit(light, 1);
        world.flame_place_light(light, &middle);
        world.flame_size_light(light, radius, length);
        let parity = world.flame_frame_parity();
        world.flame_colour_light(light, parity);
    }
    for _ in 0..2 {
        for _ in 0..2 {
            let fraction = world.flame_random(0.0, 0.1);
            let mut position = Vec3::default();
            lerp(&mut position, &origin, &end, fraction);
            flame_sprite(world, player, &position);
        }
    }
    for i in 0..AREA_HITS {
        let mut position = Vec3::default();
        lerp(&mut position, &origin, &end, (i as f32 + 0.5) / 3.0);
        world.flame_area_hit(player, &position, AREA_RADIUS, AREA_KIND);
    }
}

/// Feeds the beam from the ray source and steps the length toward its target
/// (`func_80800008_baflamethrower`): the ray (origin, direction) and the length from before the
/// step go to the beam, then the length moves 20 closer to the target.
///
/// # Panics
/// "flamethrower: no ray source" where the original calls its null pointer (glitch candidate
/// N-1).
#[doc(alias = "func_80800008_baflamethrower")]
pub fn feed_beam<W: FlameWorld>(world: &mut W, player: PlayerSlot) {
    let source = world
        .player(player)
        .flamethrower
        .ray
        .expect("flamethrower: no ray source");
    let (origin, direction) = world.flame_ray(player, source);
    let player_state = world.player_mut(player);
    let length = player_state.flamethrower.length;
    player_state.flame_beam.set_origin(&origin);
    player_state.flame_beam.set_direction(&direction);
    player_state.flame_beam.set_length(length);
    let flame = &mut player_state.flamethrower;
    flame.length = approach(flame.length, flame.target, LENGTH_STEP);
}

/// Sets the flamethrower's mode (`func_80800088_baflamethrower`): from ready or stopping the
/// stopping mode is refused; ready starts at length 0 and feeds the beam; firing starts at 150
/// aiming at 300 and feeds the beam; stopping aims at 150 and bursts.
pub fn set_flame_mode<W: FlameWorld>(world: &mut W, player: PlayerSlot, mode: FlameMode) {
    let flame = &mut world.player_mut(player).flamethrower;
    let previous = flame.mode;
    if matches!(previous, FlameMode::Ready | FlameMode::Stopping) && mode == FlameMode::Stopping {
        return;
    }
    flame.mode = mode;
    match mode {
        FlameMode::Off => {}
        FlameMode::Ready => {
            flame.target = 0.0;
            flame.length = flame.target;
            feed_beam(world, player);
        }
        FlameMode::Firing => {
            flame.length = 150.0;
            flame.target = 300.0;
            feed_beam(world, player);
        }
        FlameMode::Stopping => {
            flame.target = 150.0;
            flame_burst(world, player);
        }
    }
}

/// Stops the flamethrower (`baflamethrower_entrypoint_1`): the mode off, the beam released.
#[doc(alias = "baflamethrower_entrypoint_1")]
pub fn stop_flamethrower<W: FlameWorld>(world: &mut W, player: PlayerSlot) {
    set_flame_mode(world, player, FlameMode::Off);
    free_beam(world, player);
}

/// Starts the flamethrower (`baflamethrower_entrypoint_2`): the beam set up, the ray source
/// stored, the mode byte 0, then the ready mode.
#[doc(alias = "baflamethrower_entrypoint_2")]
pub fn start_flamethrower<W: FlameWorld>(
    world: &mut W,
    player: PlayerSlot,
    source: FlameRaySource,
) {
    set_up_beam(world, player);
    let flame = &mut world.player_mut(player).flamethrower;
    flame.ray = Some(source);
    flame.mode = FlameMode::Off;
    set_flame_mode(world, player, FlameMode::Ready);
}

/// Fires (`baflamethrower_entrypoint_3`): the firing mode.
#[doc(alias = "baflamethrower_entrypoint_3")]
pub fn fire_flamethrower<W: FlameWorld>(world: &mut W, player: PlayerSlot) {
    set_flame_mode(world, player, FlameMode::Firing);
}

/// Ends the fire (`baflamethrower_entrypoint_4`): the stopping mode.
#[doc(alias = "baflamethrower_entrypoint_4")]
pub fn end_flamethrower<W: FlameWorld>(world: &mut W, player: PlayerSlot) {
    set_flame_mode(world, player, FlameMode::Stopping);
}

/// The flamethrower's frame (`baflamethrower_entrypoint_5`): firing feeds the beam; stopping
/// feeds it and, when the length has reached its target exactly, goes back to ready; then the
/// beam's own frame.
#[doc(alias = "baflamethrower_entrypoint_5")]
pub fn update_flamethrower<W: FlameWorld>(world: &mut W, player: PlayerSlot) {
    match world.player(player).flamethrower.mode {
        FlameMode::Firing => feed_beam(world, player),
        FlameMode::Stopping => {
            feed_beam(world, player);
            let flame = &world.player(player).flamethrower;
            if flame.length == flame.target {
                set_flame_mode(world, player, FlameMode::Ready);
            }
        }
        FlameMode::Off | FlameMode::Ready => {}
    }
    update_beam(world, player);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_direction_is_normalised() {
        let mut beam = FlameBeam::default();
        beam.set_direction(&Vec3::new(3.0, 0.0, 4.0));
        assert!((beam.direction.x - 0.6).abs() < 1e-6);
        assert!((beam.direction.z - 0.8).abs() < 1e-6);
    }

    #[test]
    fn the_origin_and_the_length_are_stored_as_given() {
        let mut beam = FlameBeam::default();
        beam.set_origin(&Vec3::new(1.0, 2.0, 3.0));
        beam.set_length(7.5);
        assert_eq!(beam.origin, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(beam.length, 7.5);
    }
}
