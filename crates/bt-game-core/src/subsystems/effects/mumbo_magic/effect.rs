//! `subsystems::effects::mumbo_magic::effect` (`overlays/su/mumbofx.c`, overlay `sumumbofx`; plan
//! `4d/l5/mumbo_magic.md`, F1 to F22): the sparkles of a Mumbo spell.
//!
//! A [`MagicEffect`] is the header and the sparkles that the original keeps in an extra data block
//! of an actor (0x64 bytes and 0x2C bytes per sparkle). The holder (the spell bag, the
//! transformations' spells) takes it out of the block, calls, and stores it back (R-object).
//!
//! - **\[E\]** What needs only the effect is a method of [`MagicEffect`] (the setters, the readers,
//!   [`MagicEffect::progress`], [`MagicEffect::randomise`], the four modes); what needs the world is
//!   a free function over [`MagicBounds`]: the block, the random stream, the camera, the music, the
//!   light, the sprite batch and the tint.
//! - **\[E\]** The world's calls are [`MagicServices`]'s, one method per callee, and [`MagicBlocks`]'s
//!   (the data block's allocation and its typed view). The numbers of draws and the order of the
//!   calls are behaviour (plan §2): the port keeps the original's order.
//! - **\[D\]** The plan has the four begin functions as free functions that take the world; they use
//!   none of it, so they are methods of the effect ([`MagicEffect::begin_steady`] and the
//!   others). The concrete world's `EffectsWorld` forwards to them.
//! - **\[D\]** Draw order of the sparkles' fields in [`MagicEffect::randomise`]: the original draws
//!   the first speed (+0x08) after the second (+0x0C), as [`reset_magic_effect`] does; the plan's
//!   table says the reverse (C lookup of `sumumbofx_entrypoint_3`).
//! - **\[D\]** The helpers [`blend_from_player`], [`animate_sparkle`], [`update_light_colour`] and
//!   [`free_magic_light`] are `pub` so that the oracle's adapters reach them (the original's TU-local
//!   functions have their own entries in the specification).
//! - **\[G\]** A range of sparkles outside the effect, and a missing block, are where the original
//!   reads beside the block (panics with unique messages; DEVIATIONS rows).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::world::{ActorWorld, AssetRef};
use crate::actors::player::PlayerSlot;
use bt_core::math::color::{IntRgb, lerp_int_rgb};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::rng::Rng;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::trig::sin_degrees;
use bt_core::math::vec3::{
    Vec3, add_assign, distance_squared, rotate_x_then_y, rotate_xyz, scale_assign, set_xz_direction,
};
use bt_core::time::FrameTime;
use bt_render::gfx::display_list::DisplayList;
use std::ops::Range;

/// The strength of a magic effect's screen tint (L5 `mumbo_magic.md`); the stored −1 is
/// [`TintStrength::NONE`] (no tint).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TintStrength(pub i32);

impl TintStrength {
    /// The stored −1: the effect does not tint.
    pub const NONE: TintStrength = TintStrength(-1);
}

/// T3. The effect's mode (the 7-bit field at +0x60): the four `begin` functions set one of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MagicMode {
    /// Full size, the fade of the sparkles counts up (`sumumbofx_entrypoint_17`).
    #[default]
    Steady = 0,
    /// The size follows the progress of the effect (`_15`).
    FadeIn = 1,
    /// The size follows the progress reversed (`_16`).
    FadeOut = 2,
    /// Full size without the fade counting up (`_18`).
    Held = 3,
}

/// T2. One sparkle (0x2C bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MagicSparkle {
    /// The angle around the centre (+0x00), in degrees.
    pub angle: f32,
    /// The height in a column, the second angle on a sphere (+0x04): one field with two readings.
    pub elevation: f32,
    /// What the elevation grows by (+0x08).
    pub elevation_speed: f32,
    /// What the angle grows by (+0x0C).
    pub turn_speed: f32,
    /// Where the sparkle is (+0x10).
    pub position: Vec3,
    /// The size it is drawn at (+0x1C).
    pub size: f32,
    /// The phase of its twinkle (+0x20), in seconds.
    pub phase: f32,
    /// The period of its twinkle (+0x24), in seconds.
    pub period: f32,
    /// How far it is faded in (+0x28), 0 to 1.
    pub fade: f32,
}

/// T1. The Mumbo spell's sparkles (the interface's T21): the 0x64 bytes of header and the
/// sparkles, in the order of the offsets.
#[derive(Clone, Debug, PartialEq)]
pub struct MagicEffect {
    /// The sprite asset the sparkles are drawn with (+0x00; the stored `s16`, sign-extended).
    pub sprite: i32,
    /// The intensity (+0x04), 0 to 1.
    pub intensity: f32,
    /// The sum of the sparkles' fades (+0x08).
    pub fade_sum: f32,
    /// The scale of the sparkles (+0x0C).
    pub scale: f32,
    /// The time left (+0x10), in seconds.
    pub time_left: f32,
    /// The duration of the mode (+0x14), in seconds.
    pub duration: f32,
    /// The clock of the fade-in (+0x18), in seconds.
    pub spawn_clock: f32,
    /// Where the effect is (+0x1C).
    pub position: Vec3,
    /// The centre the distance fade measures from (+0x28).
    pub fade_centre: Vec3,
    /// The squared distance below which the fade does not act (+0x34).
    pub near_squared: f32,
    /// The squared distance beyond which the effect is gone (+0x38).
    pub far_squared: f32,
    /// The light's colour at full intensity (+0x3C).
    pub light_colour: IntRgb,
    /// The tint's colour (+0x48).
    pub tint_colour: IntRgb,
    /// The tint's strength (+0x54).
    pub tint_strength: TintStrength,
    /// How many sparkles are faded in so far (+0x5A).
    pub spawned: i16,
    /// The halfword at +0x5C: reset to 0 and read by nothing.
    pub unused_5c: i16,
    /// The point light's id (+0x5E); 0 for none.
    pub light: i16,
    /// The mode (+0x60, bits 1 to 7).
    pub mode: MagicMode,
    /// The intensity has changed since the light's colour was set (+0x60, bit 0).
    pub dirty: bool,
    /// The effect was drawn since the last update (+0x61).
    pub drawn: bool,
    /// What the music does (+0x62; only 2 plays the Mumbo track).
    pub music_mode: u8,
    /// Whether the volume and the tint fade with the distance (+0x63).
    pub fades_with_distance: bool,
    /// The sparkles (+0x64; their number is the count at +0x58).
    pub sparkles: Vec<MagicSparkle>,
}

impl Default for MagicEffect {
    /// An effect without sparkles, all zero.
    fn default() -> Self {
        MagicEffect {
            sprite: 0,
            intensity: 0.0,
            fade_sum: 0.0,
            scale: 0.0,
            time_left: 0.0,
            duration: 0.0,
            spawn_clock: 0.0,
            position: Vec3::ZERO,
            fade_centre: Vec3::ZERO,
            near_squared: 0.0,
            far_squared: 0.0,
            light_colour: IntRgb::default(),
            tint_colour: IntRgb::default(),
            tint_strength: TintStrength(0),
            spawned: 0,
            unused_5c: 0,
            light: 0,
            mode: MagicMode::Steady,
            dirty: false,
            drawn: false,
            music_mode: 0,
            fades_with_distance: false,
            sparkles: Vec::new(),
        }
    }
}

/// The Mumbo track (`func_800FCAE0`'s first argument in the effect's music calls).
const MUSIC_TRACK: i32 = 0x1C;
/// The sparkle's offset from the bag's point used while a sparkle is not yet faded in: the height
/// the blend's target point is brought below.
const BLEND_MAX_HEIGHT: f32 = 125.0;
/// The radius of the blend's target point.
const BLEND_RADIUS: f32 = 40.0;
/// Sizes up to this are not drawn.
const MIN_DRAWN_SIZE: f32 = 0.005;

impl MagicEffect {
    /// The bytes of the original's header.
    pub const HEADER_BYTES: u32 = 0x64;
    /// The bytes of one sparkle.
    pub const SPARKLE_BYTES: u32 = 0x2C;

    /// An effect with `count` sparkles, all zero (what the allocation of the block holds).
    pub fn with_sparkles(count: usize) -> MagicEffect {
        MagicEffect {
            sparkles: vec![MagicSparkle::default(); count],
            ..MagicEffect::default()
        }
    }

    /// The size of the original's data block for `count` sparkles.
    pub fn block_bytes(count: usize) -> u32 {
        MagicEffect::HEADER_BYTES + MagicEffect::SPARKLE_BYTES * count as u32
    }

    /// F4. Draws every sparkle at random (offset 0 to `max_offset`): the period, the phase (0 to the
    /// period), the angle, the elevation, the second speed, the first speed.
    #[doc(alias = "sumumbofx_entrypoint_3")]
    pub fn randomise(&mut self, rng: &mut Rng, max_offset: f32) {
        for sparkle in &mut self.sparkles {
            sparkle.period = rng.next_float_in(0.4, 0.8);
            sparkle.phase = rng.next_float_in(0.0, sparkle.period);
            sparkle.angle = rng.next_float_in(0.0, 359.0);
            sparkle.elevation = rng.next_float_in(0.0, max_offset);
            sparkle.turn_speed = rng.next_float_in(8.0, 16.0);
            sparkle.elevation_speed = rng.next_float_in(8.0, 16.0);
        }
    }

    /// F5. Sets every sparkle and the whole effect to full: every fade 1 (the sum is their count),
    /// the intensity 1 (the effect is dirty when it changed).
    #[doc(alias = "sumumbofx_entrypoint_4")]
    pub fn fill(&mut self) {
        self.fade_sum = 0.0;
        for sparkle in &mut self.sparkles {
            sparkle.fade = 1.0;
            self.fade_sum += 1.0;
        }
        if self.intensity != 1.0 {
            self.intensity = 1.0;
            self.dirty = true;
        }
    }

    /// F9. How far the mode has run: 1 − time left / duration (an infinity or a NaN for a duration
    /// of 0, as the original).
    #[doc(alias = "sumumbofx_entrypoint_26")]
    pub fn progress(&self) -> f32 {
        1.0 - self.time_left / self.duration
    }

    /// F15's shared body: sets the mode (the dirty bit stays) and the duration.
    fn begin_mode(&mut self, mode: MagicMode, duration: f32) {
        self.mode = mode;
        self.set_duration(duration);
    }

    /// F15. Starts the steady mode for a duration.
    #[doc(alias = "sumumbofx_entrypoint_17")]
    #[doc(alias = "begin_magic_mode_0")]
    pub fn begin_steady(&mut self, duration: f32) {
        self.begin_mode(MagicMode::Steady, duration);
    }

    /// F15. Starts the fade-in for a duration.
    #[doc(alias = "sumumbofx_entrypoint_15")]
    #[doc(alias = "begin_magic_mode_1")]
    pub fn begin_fade_in(&mut self, duration: f32) {
        self.begin_mode(MagicMode::FadeIn, duration);
    }

    /// F15. Starts the fade-out for a duration.
    #[doc(alias = "sumumbofx_entrypoint_16")]
    #[doc(alias = "begin_magic_mode_2")]
    pub fn begin_fade_out(&mut self, duration: f32) {
        self.begin_mode(MagicMode::FadeOut, duration);
    }

    /// F15. Starts the held mode for a duration.
    #[doc(alias = "sumumbofx_entrypoint_18")]
    #[doc(alias = "begin_magic_mode_3")]
    pub fn begin_held(&mut self, duration: f32) {
        self.begin_mode(MagicMode::Held, duration);
    }

    /// F20. Sets the time left and the duration to `duration`.
    #[doc(alias = "sumumbofx_entrypoint_20")]
    pub fn set_duration(&mut self, duration: f32) {
        self.time_left = duration;
        self.duration = duration;
    }

    /// F21. The alpha that is the complement of the mean fade times the intensity: 255 − mean fade ×
    /// intensity × 255.
    ///
    /// # Panics
    ///
    /// If the result does not fit an `i32` (no sparkles: the mean is a NaN or an infinity).
    #[doc(alias = "sumumbofx_entrypoint_10")]
    pub fn alpha(&self) -> i32 {
        let mean = self.fade_sum / self.sparkles.len() as f32;
        truncate_to_i32(255.0 - mean * self.intensity * 255.0)
    }

    /// F22. Sets what the music does (the argument's low byte; only 2 plays the track).
    #[doc(alias = "sumumbofx_entrypoint_19")]
    pub fn set_music_mode(&mut self, mode: u32) {
        self.music_mode = mode as u8;
    }

    /// F22. The time left, in seconds.
    #[doc(alias = "sumumbofx_entrypoint_21")]
    pub fn time_left(&self) -> f32 {
        self.time_left
    }

    /// F22. The intensity.
    #[doc(alias = "sumumbofx_entrypoint_22")]
    pub fn intensity(&self) -> f32 {
        self.intensity
    }

    /// F22. Sets the intensity (the dirty bit is not touched).
    #[doc(alias = "sumumbofx_entrypoint_23")]
    pub fn set_intensity(&mut self, intensity: f32) {
        self.intensity = intensity;
    }

    /// F22. Sets the scale of the sparkles.
    #[doc(alias = "sumumbofx_entrypoint_24")]
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }

    /// F22. Sets the screen tint's strength and colour.
    #[doc(alias = "sumumbofx_entrypoint_25")]
    pub fn set_tint(&mut self, strength: TintStrength, colour: &IntRgb) {
        self.tint_strength = strength;
        self.tint_colour = *colour;
    }

    /// F22. Whether the time has run out (the original's `_27` calls `_21` without its argument; the
    /// effect is the one meant).
    #[doc(alias = "sumumbofx_entrypoint_27")]
    pub fn is_finished(&self) -> bool {
        self.time_left() <= 0.0
    }

    /// F22. Lets the volume and the tint fade with the distance from `centre`: full inside `near`,
    /// none beyond `far`.
    #[doc(alias = "sumumbofx_entrypoint_28")]
    pub fn fade_with_distance(&mut self, centre: &Vec3, near: f32, far: f32) {
        self.fades_with_distance = true;
        self.fade_centre = *centre;
        self.near_squared = near * near;
        self.far_squared = far * far;
    }

    /// Whether the effect owns a point light.
    pub fn has_light(&self) -> bool {
        self.light != 0
    }

    /// Whether the effect plays the Mumbo track.
    pub fn plays_music(&self) -> bool {
        self.music_mode == 2
    }
}

/// The data block of an actor that holds the effect, as the world keeps it (`func_80100074` and
/// `func_80100094`; the owner is `actors::framework::array`).
pub trait MagicBlocks {
    /// `func_80100074`. Gives the block `block` of the actor room for `sparkles` sparkles (the size
    /// asked for is [`MagicEffect::block_bytes`]); the block holds an effect of that many zero
    /// sparkles.
    fn allocate_magic_block(&mut self, actor: ActorIndex, block: u32, sparkles: usize);
    /// `func_80100074` with 0. Frees the block.
    fn free_magic_block(&mut self, actor: ActorIndex, block: u32);
    /// `func_80100094`. The effect in the block, to read and to change in place; `None` for no
    /// block.
    fn magic_effect_mut(&mut self, actor: ActorIndex, block: u32) -> Option<&mut MagicEffect>;
    /// Takes the effect out of its block so that the world's own functions can run on it (R-object;
    /// no call of the original: the holder has fetched the block with
    /// [`MagicBlocks::magic_effect_mut`] before).
    ///
    /// # Panics
    ///
    /// If the block is not there.
    fn detach_magic_effect(&mut self, actor: ActorIndex, block: u32) -> MagicEffect;
    /// Puts a detached effect back into its block.
    fn attach_magic_effect(&mut self, actor: ActorIndex, block: u32, effect: MagicEffect);
}

/// What the effect asks of the rest of the game, one method per original callee (plan §0.3).
pub trait MagicServices {
    /// The random streams (`func_800DC178`, `bt_core::math::rng::Rng`).
    fn rng_mut(&mut self) -> &mut Rng;
    /// The frame's time step (`func_800D8FF8`, `func_800D9078`).
    fn frame_time(&self) -> &FrameTime;
    /// `func_8010D254`. Where the main player is.
    fn main_player_position(&mut self) -> Vec3;
    /// `func_800F54E4`. The main player's slot.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F5A00`. Where a player is.
    fn position_of_player(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800FCAE0`. Fades a music track to a volume.
    fn fade_music_track(&mut self, track: i32, volume: i32, step: i32);
    /// `func_800FCA90`. Stops a music track once its volume is 0.
    fn stop_track_at_zero(&mut self, track: i32);
    /// `func_800C8A98`. Takes a point light; its id (0 for none).
    fn allocate_light(&mut self) -> i16;
    /// `func_800C8B84`. Returns a light to its defaults.
    fn reset_light(&mut self, light: i16);
    /// `func_800C8CB8`. Moves a light.
    fn set_light_position(&mut self, light: i16, position: &Vec3);
    /// `func_800C8D4C`. Sets a light's two radii.
    fn set_light_radii(&mut self, light: i16, radii: &[f32; 2]);
    /// `func_800C8E84`. Sets a light's colour.
    fn set_light_colour(&mut self, light: i16, colour: &IntRgb);
    /// `func_800D674C`. The sprite asset of an id; `None` where it is not loaded.
    fn sprite_asset(&mut self, sprite: i32) -> Option<AssetRef>;
    /// `func_800E2588`. Sets the sprite renderer's combine mode.
    fn set_sprite_combine_mode(&mut self, mode: u32);
    /// `func_800E2594`. Opens a batch of a sprite.
    fn begin_sprite_batch(&mut self, gfx: &mut DisplayList, sprite: Option<AssetRef>);
    /// `func_800E24D8`. Sets the "keep small" option of the sprite renderer.
    fn set_sprite_keep_small(&mut self, value: u32);
    /// `func_800E2720`. Draws a billboard of the batch (frame 0, not flipped).
    fn draw_sprite_billboard(
        &mut self,
        gfx: &mut DisplayList,
        position: &Vec3,
        scale: &Vec3,
        alpha: i32,
    );
    /// `func_800E2A14`. Closes the batch.
    fn end_sprite_batch(&mut self, gfx: &mut DisplayList);
    /// `func_800B99CC` (`bt_render::effects::tint::tint_active_scissor`). Tints the pane that is
    /// drawn into.
    fn tint_pane(&mut self, gfx: &mut DisplayList, alpha: i32, colour: &IntRgb);
}

/// What the effect functions need of the world (plan §4, the stand-in `MagicBounds`).
pub trait MagicBounds: ActorWorld + MagicBlocks + MagicServices {}

impl<W> MagicBounds for W where W: ActorWorld + MagicBlocks + MagicServices {}

/// Runs `f` on the effect of a block that the holder has fetched (see
/// [`MagicBlocks::magic_effect_mut`]): the effect is detached for the call and attached again.
pub fn with_magic_effect<W: MagicBounds, R>(
    world: &mut W,
    actor: ActorIndex,
    block: u32,
    f: impl FnOnce(&mut W, &mut MagicEffect) -> R,
) -> R {
    let mut effect = world.detach_magic_effect(actor, block);
    let result = f(world, &mut effect);
    world.attach_magic_effect(actor, block, effect);
    result
}

/// F1. Makes an effect of `count` sparkles in the block `block` of an actor: its sprite, its place
/// (the actor's) and no distance fade. The rest of the effect is what the allocation holds; the
/// holders call [`reset_magic_effect`] next.
///
/// # Panics
///
/// For a negative `count`, and if the block is not there after the allocation.
#[doc(alias = "sumumbofx_entrypoint_0")]
pub fn create_magic_effect<W: MagicBounds>(
    world: &mut W,
    actor: ActorIndex,
    block: u32,
    count: i32,
    sprite: i16,
) {
    let sparkles = usize::try_from(count).expect("a magic effect with a negative count");
    world.allocate_magic_block(actor, block, sparkles);
    let position = world.actors().get(actor).position;
    let effect = world
        .magic_effect_mut(actor, block)
        .expect("the magic effect's block is allocated");
    effect.sprite = i32::from(sprite);
    effect.position = position;
    effect.fades_with_distance = false;
}

/// F2. Frees the effect of a block: its light, and the Mumbo track if the effect plays it (faded to
/// 0, then stopped), then the block.
///
/// # Panics
///
/// If the block is not there (the original reads through NULL).
#[doc(alias = "sumumbofx_entrypoint_1")]
pub fn free_magic_effect<W: MagicBounds>(world: &mut W, actor: ActorIndex, block: u32) {
    let effect = world
        .magic_effect_mut(actor, block)
        .expect("the magic effect's block is there to free");
    let (light, plays_music) = (effect.light, effect.plays_music());
    if light != 0 {
        free_magic_light(world, light);
    }
    if plays_music {
        world.fade_music_track(MUSIC_TRACK, 0, 20000);
        world.stop_track_at_zero(MUSIC_TRACK);
    }
    world.free_magic_block(actor, block);
}

/// F3. Resets the effect (no sparkles faded in, steady, no light, not drawn, the music mode 2, no
/// tint, times 0, intensity 0, scale 1) and draws every sparkle at random: the period, the phase,
/// the angle, the second speed, the first speed.
#[doc(alias = "sumumbofx_entrypoint_2")]
pub fn reset_magic_effect<W: MagicBounds>(world: &mut W, effect: &mut MagicEffect) {
    effect.spawned = 0;
    effect.unused_5c = 0;
    effect.mode = MagicMode::Steady;
    effect.light = 0;
    effect.drawn = false;
    effect.music_mode = 2;
    effect.tint_strength = TintStrength::NONE;
    effect.time_left = 0.0;
    effect.duration = 0.0;
    effect.spawn_clock = 0.0;
    effect.intensity = 0.0;
    effect.scale = 1.0;
    for sparkle in &mut effect.sparkles {
        sparkle.size = 0.0;
        sparkle.period = world.rng_mut().next_float_in(0.4, 0.8);
        sparkle.phase = world.rng_mut().next_float_in(0.0, sparkle.period);
        sparkle.angle = world.rng_mut().next_float_in(0.0, 359.0);
        sparkle.elevation = 0.0;
        sparkle.turn_speed = world.rng_mut().next_float_in(8.0, 16.0);
        sparkle.elevation_speed = world.rng_mut().next_float_in(8.0, 16.0);
    }
}

/// F6. Moves a sparkle that is not yet faded in towards a point around the main player: the point
/// at the sparkle's angle and `radius`, as high as the elevation × 0.75 brought below `max_height`
/// by repeated subtraction, blended by the fade.
#[doc(alias = "func_808003E4_sumumbofx")]
pub fn blend_from_player<W: MagicServices>(
    world: &mut W,
    sparkle: &mut MagicSparkle,
    max_height: f32,
    radius: f32,
) {
    let player = world.main_player_position();
    let mut point = Vec3::ZERO;
    set_xz_direction(&mut point, sparkle.angle, radius);
    point.y = sparkle.elevation * 0.75;
    while max_height < point.y {
        point.y -= max_height;
    }
    add_assign(&mut point, &player);
    scale_assign(&mut point, 1.0 - sparkle.fade);
    scale_assign(&mut sparkle.position, sparkle.fade);
    add_assign(&mut sparkle.position, &point);
}

/// F7. Fades the sparkles in one after the other (those up to `spawned`: the fade's step is a
/// 0.075 of the rest, at least 0.02, and 1 from 0.98 on) and lets the next ones start by the clock
/// over `spawn_time`. `true` when all are in.
///
/// # Panics
///
/// If the clock's share does not fit an `i32`.
#[doc(alias = "sumumbofx_entrypoint_5")]
pub fn fade_in_magic_effect<W: MagicServices>(
    world: &mut W,
    effect: &mut MagicEffect,
    spawn_time: f32,
) -> bool {
    let count = effect.sparkles.len();
    let spawned = i64::from(effect.spawned);
    let mut done = 0;
    effect.fade_sum = 0.0;
    for (index, sparkle) in effect.sparkles.iter_mut().enumerate() {
        if spawned >= index as i64 {
            let fade = sparkle.fade;
            if fade < 0.98 {
                let raw_step = (1.0 - fade) * 0.075;
                let step = if raw_step < 0.02 { 0.02 } else { raw_step };
                sparkle.fade = fade + step;
            } else {
                sparkle.fade = 1.0;
                done += 1;
            }
        }
        effect.fade_sum += sparkle.fade;
    }
    let share = remap_clamped(effect.spawn_clock, 0.0, spawn_time, 0.0, count as f32);
    effect.spawned = truncate_to_i32(share) as i16;
    effect.spawn_clock += world.frame_time().delta();
    done >= count
}

/// F8. Advances a sparkle's phase (once around by the period) and sets its size from the mode:
/// the sine of the phase over the period × the scale, and in the two fading modes × the progress
/// (reversed for the fade-out); the steady mode also counts the fade up by 0.02 (at most 1).
#[doc(alias = "func_8080060C_sumumbofx")]
pub fn animate_sparkle<W: MagicServices>(
    world: &mut W,
    mode: MagicMode,
    effect_scale: f32,
    sparkle: &mut MagicSparkle,
    progress: f32,
) {
    let scale = sparkle.fade * effect_scale + (1.0 - sparkle.fade) * 0.25;
    sparkle.phase += world.frame_time().delta();
    if sparkle.phase >= sparkle.period {
        sparkle.phase -= sparkle.period;
    }
    let twinkle = |sparkle: &MagicSparkle| {
        sin_degrees(remap_clamped(
            sparkle.phase,
            0.0,
            sparkle.period,
            0.0,
            180.0,
        )) * 0.7
            + 0.3
    };
    match mode {
        MagicMode::FadeOut => sparkle.size = twinkle(sparkle) * ((1.0 - progress) * scale),
        MagicMode::FadeIn => sparkle.size = twinkle(sparkle) * (progress * scale),
        MagicMode::Steady => {
            sparkle.fade += 0.02;
            if sparkle.fade > 1.0 {
                sparkle.fade = 1.0;
            }
            sparkle.size = twinkle(sparkle) * scale;
        }
        MagicMode::Held => sparkle.size = twinkle(sparkle) * scale,
    }
}

/// The sparkles `first..last` as indices, or none for an empty range.
///
/// # Panics
///
/// If the range is not empty and lies outside the effect (the original reads beside the block).
fn sparkle_range(count: usize, first: i32, last: i32) -> Range<usize> {
    if first >= last {
        return 0..0;
    }
    assert!(
        first >= 0 && last as usize <= count,
        "magic sparkle range outside the effect"
    );
    first as usize..last as usize
}

/// The tail the column and the sphere share: the centre added, the point turned by the rotation,
/// the offset added, and a sparkle that is not yet faded in blended towards the player.
fn place_sparkle<W: MagicServices>(
    world: &mut W,
    sparkle: &mut MagicSparkle,
    centre: &Vec3,
    offset: Option<&Vec3>,
    rotation: Option<&Vec3>,
) {
    add_assign(&mut sparkle.position, centre);
    if let Some(angles) = rotation {
        let point = sparkle.position;
        rotate_xyz(&mut sparkle.position, angles, point.x, point.y, point.z);
    }
    if let Some(offset) = offset {
        add_assign(&mut sparkle.position, offset);
    }
    if sparkle.fade < 1.0 {
        blend_from_player(world, sparkle, BLEND_MAX_HEIGHT, BLEND_RADIUS);
    }
}

/// F10. Moves the sparkles `first..last` as a column that rises around `centre` (to `max_height`,
/// at `radius`); an optional rotation (Euler angles) turns each point and an optional offset is
/// added and becomes the effect's position.
///
/// # Panics
///
/// If the range lies outside the effect.
#[doc(alias = "sumumbofx_entrypoint_6")]
#[allow(clippy::too_many_arguments)] // the interface plan's signature (§5.2.1)
pub fn update_magic_column<W: MagicServices>(
    world: &mut W,
    effect: &mut MagicEffect,
    max_height: f32,
    radius: f32,
    first: i32,
    last: i32,
    centre: &Vec3,
    offset: Option<&Vec3>,
    rotation: Option<&Vec3>,
) {
    let progress = effect.progress();
    let range = sparkle_range(effect.sparkles.len(), first, last);
    let (mode, scale) = (effect.mode, effect.scale);
    for sparkle in &mut effect.sparkles[range] {
        animate_sparkle(world, mode, scale, sparkle, progress);
        sparkle.elevation += sparkle.elevation_speed;
        if max_height < sparkle.elevation {
            sparkle.elevation = 0.0;
            if mode != MagicMode::FadeIn && mode != MagicMode::FadeOut {
                sparkle.size = 0.25;
            }
        }
        sparkle.angle += sparkle.turn_speed;
        if sparkle.angle > 359.0 {
            sparkle.angle = 0.0;
        }
        set_xz_direction(&mut sparkle.position, sparkle.angle, radius);
        sparkle.position.y = sparkle.elevation;
        place_sparkle(world, sparkle, centre, offset, rotation);
    }
    if let Some(offset) = offset {
        effect.position = *offset;
    }
}

/// F11. Moves the sparkles `first..last` on a sphere of `radius` around `centre` (the elevation
/// turns by 0.15 of its speed, the angle by 0.3); the optional rotation and offset as in
/// [`update_magic_column`].
///
/// # Panics
///
/// If the range lies outside the effect.
#[doc(alias = "sumumbofx_entrypoint_7")]
#[allow(clippy::too_many_arguments)] // the interface plan's signature (§5.2.1)
pub fn update_magic_sphere<W: MagicServices>(
    world: &mut W,
    effect: &mut MagicEffect,
    radius: f32,
    first: i32,
    last: i32,
    centre: &Vec3,
    offset: Option<&Vec3>,
    rotation: Option<&Vec3>,
) {
    let progress = effect.progress();
    let range = sparkle_range(effect.sparkles.len(), first, last);
    let (mode, scale) = (effect.mode, effect.scale);
    for sparkle in &mut effect.sparkles[range] {
        animate_sparkle(world, mode, scale, sparkle, progress);
        sparkle.elevation += sparkle.elevation_speed * 0.15;
        if sparkle.elevation > 359.0 {
            while sparkle.elevation > 359.0 {
                sparkle.elevation -= 360.0;
            }
            if mode != MagicMode::FadeIn && mode != MagicMode::FadeOut {
                sparkle.size = 0.25;
            }
        }
        sparkle.angle += sparkle.turn_speed * 0.3;
        if sparkle.angle > 359.0 {
            sparkle.angle = 0.0;
        }
        rotate_x_then_y(
            &mut sparkle.position,
            sparkle.elevation,
            sparkle.angle,
            0.0,
            0.0,
            radius,
        );
        place_sparkle(world, sparkle, centre, offset, rotation);
    }
    if let Some(offset) = offset {
        effect.position = *offset;
    }
}

/// F12. Draws the sparkles as one batch of the effect's sprite: a billboard for each with a size
/// above 0.005, at its position, alpha from the intensity.
///
/// # Panics
///
/// If the alpha does not fit an `i32`.
#[doc(alias = "sumumbofx_entrypoint_8")]
pub fn draw_magic_effect<W: MagicServices>(
    world: &mut W,
    effect: &mut MagicEffect,
    gfx: &mut DisplayList,
) {
    effect.drawn = true;
    let sprite = world.sprite_asset(effect.sprite);
    world.set_sprite_combine_mode(2);
    world.begin_sprite_batch(gfx, sprite);
    world.set_sprite_keep_small(1);
    for sparkle in &effect.sparkles {
        let size = sparkle.size;
        if size > MIN_DRAWN_SIZE {
            let scale = Vec3::new(size, size, size);
            let alpha = truncate_to_i32(effect.intensity * 127.0 + 128.0);
            world.draw_sprite_billboard(gfx, &sparkle.position, &scale, alpha);
        }
    }
    world.end_sprite_batch(gfx);
}

/// Where a squared distance lies against the effect's near and far squares.
enum DistanceBand {
    /// Below the near square: not faded.
    Near,
    /// Above the far square: gone.
    Far,
    /// Between: the share that is left.
    Between(f32),
}

/// The band of the main player's distance from the effect's fade centre (the camera's position:
/// the main player's).
fn distance_band<W: MagicServices>(world: &mut W, effect: &MagicEffect) -> DistanceBand {
    let player = world.main_player();
    let camera = world.position_of_player(player);
    let squared = distance_squared(&effect.fade_centre, &camera);
    if squared < effect.near_squared {
        DistanceBand::Near
    } else if effect.far_squared < squared {
        DistanceBand::Far
    } else {
        DistanceBand::Between(remap_clamped(
            squared,
            effect.near_squared,
            effect.far_squared,
            1.0,
            0.0,
        ))
    }
}

/// F13. Tints the screen (not for the strength NONE) by the mode (the fade-in's share of the time,
/// 1 for steady and held, the fade-out's) and, with the distance fade, by the main player's
/// distance from the fade centre.
///
/// # Panics
///
/// If the strength times the factor does not fit an `i32`.
#[doc(alias = "sumumbofx_entrypoint_9")]
pub fn apply_magic_tint<W: MagicServices>(
    world: &mut W,
    effect: &mut MagicEffect,
    gfx: &mut DisplayList,
) {
    if effect.tint_strength == TintStrength::NONE {
        return;
    }
    let mut factor = match effect.mode {
        MagicMode::FadeIn => remap_clamped(effect.time_left, effect.duration, 0.0, 0.0, 1.0),
        MagicMode::Steady | MagicMode::Held => 1.0,
        MagicMode::FadeOut => remap_clamped(effect.time_left, effect.duration, 0.0, 1.0, 0.0),
    };
    if effect.fades_with_distance {
        match distance_band(world, effect) {
            DistanceBand::Near => {}
            DistanceBand::Far => factor = 0.0,
            DistanceBand::Between(share) => factor *= share,
        }
    }
    let alpha = truncate_to_i32(effect.tint_strength.0 as f32 * factor);
    world.tint_pane(gfx, alpha, &effect.tint_colour);
}

/// F14. A frame of the effect: the fading modes set the intensity from the progress (the effect is
/// dirty when it changed); an effect that was drawn, with an intensity above 0.1 and the music mode
/// 2, fades the Mumbo track to the intensity (by the distance, with the distance fade); the time
/// left counts down; a dirty effect with a light sets the light's colour.
///
/// # Panics
///
/// If the music volume does not fit an `i32`.
#[doc(alias = "sumumbofx_entrypoint_14")]
pub fn update_magic_effect<W: MagicServices>(world: &mut W, effect: &mut MagicEffect) {
    match effect.mode {
        MagicMode::FadeOut => {
            let intensity = 1.0 - effect.progress();
            effect.dirty = intensity != effect.intensity;
            effect.intensity = intensity;
        }
        MagicMode::FadeIn => {
            let intensity = effect.progress();
            effect.dirty = intensity != effect.intensity;
            effect.intensity = intensity;
        }
        MagicMode::Steady | MagicMode::Held => {}
    }
    if effect.drawn && effect.intensity > 0.1 && effect.plays_music() {
        let volume_scale = if effect.fades_with_distance {
            match distance_band(world, effect) {
                DistanceBand::Near => 1.0,
                DistanceBand::Far => 0.0,
                DistanceBand::Between(share) => share,
            }
        } else {
            1.0
        };
        let volume = truncate_to_i32(effect.intensity * 20000.0 * volume_scale);
        world.fade_music_track(MUSIC_TRACK, volume, 500);
    }
    effect.drawn = false;
    world.frame_time().step_timer(&mut effect.time_left);
    if effect.dirty {
        effect.dirty = false;
        if effect.has_light() {
            update_light_colour(world, effect);
        }
    }
}

/// F16. Sets the light's colour from the effect's: the light colour blended from black by the
/// intensity.
///
/// # Panics
///
/// If a channel does not fit an `i32`.
#[doc(alias = "func_80800F8C_sumumbofx")]
pub fn update_light_colour<W: MagicServices>(world: &mut W, effect: &MagicEffect) {
    let mut colour = IntRgb::default();
    lerp_int_rgb(
        &mut colour,
        &IntRgb::default(),
        &effect.light_colour,
        effect.intensity,
    );
    world.set_light_colour(effect.light, &colour);
}

/// F17. Returns a light to its defaults (the effect keeps the id).
#[doc(alias = "sumumbofx_entrypoint_13")]
pub fn free_magic_light<W: MagicServices>(world: &mut W, light: i16) {
    world.reset_light(light);
}

/// F18. Gives the effect a point light at `position` with the two `radii`, of `colour` (set by the
/// intensity).
#[doc(alias = "sumumbofx_entrypoint_12")]
pub fn create_magic_light<W: MagicServices>(
    world: &mut W,
    effect: &mut MagicEffect,
    position: &Vec3,
    radii: &[f32; 2],
    colour: &IntRgb,
) {
    effect.light_colour = *colour;
    effect.light = world.allocate_light();
    update_light_colour(world, effect);
    set_magic_light_position(world, effect, position);
    world.set_light_radii(effect.light, radii);
}

/// F19. Moves the effect's light.
#[doc(alias = "sumumbofx_entrypoint_11")]
pub fn set_magic_light_position<W: MagicServices>(
    world: &mut W,
    effect: &MagicEffect,
    position: &Vec3,
) {
    world.set_light_position(effect.light, position);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subsystems::effects::mumbo_magic::test_world::{ACTOR, TestWorld};

    /// An effect of `count` sparkles at the stated mode, in a world with a 0.5 s time step.
    fn effect(count: usize) -> MagicEffect {
        MagicEffect {
            scale: 1.0,
            time_left: 1.0,
            duration: 2.0,
            ..MagicEffect::with_sparkles(count)
        }
    }

    fn sparkle(fade: f32) -> MagicSparkle {
        MagicSparkle {
            period: 1.0,
            fade,
            ..MagicSparkle::default()
        }
    }

    #[test]
    fn the_begin_functions_set_the_mode_and_both_times_and_keep_the_dirty_bit() {
        let mut effect = effect(1);
        effect.dirty = true;
        effect.begin_fade_out(3.0);
        assert_eq!(effect.mode, MagicMode::FadeOut);
        assert_eq!(
            (effect.time_left, effect.duration, effect.dirty),
            (3.0, 3.0, true)
        );
        effect.begin_held(1.0);
        assert_eq!(effect.mode, MagicMode::Held);
        effect.begin_fade_in(1.0);
        assert_eq!(effect.mode, MagicMode::FadeIn);
        effect.begin_steady(5.0);
        assert_eq!((effect.mode, effect.duration), (MagicMode::Steady, 5.0));
    }

    #[test]
    fn progress_is_the_share_of_the_duration_that_has_run() {
        let effect = effect(0);
        assert_eq!(effect.progress(), 0.5);
        let none = MagicEffect::default();
        assert!(!none.progress().is_finite());
    }

    #[test]
    fn fill_sets_every_fade_the_sum_and_dirties_the_effect_on_a_change() {
        let mut effect = effect(3);
        effect.intensity = 0.5;
        effect.fill();
        assert!(effect.sparkles.iter().all(|s| s.fade == 1.0));
        assert_eq!(
            (effect.fade_sum, effect.intensity, effect.dirty),
            (3.0, 1.0, true)
        );
        effect.dirty = false;
        effect.fill();
        assert!(!effect.dirty, "an intensity of 1 stays clean");
    }

    #[test]
    fn alpha_is_the_complement_of_the_mean_fade_times_the_intensity() {
        let mut effect = effect(4);
        effect.fade_sum = 2.0;
        effect.intensity = 1.0;
        assert_eq!(effect.alpha(), 127);
        effect.intensity = 0.0;
        assert_eq!(effect.alpha(), 255);
    }

    #[test]
    #[should_panic]
    fn alpha_of_no_sparkles_is_a_stop() {
        MagicEffect::default().alpha();
    }

    #[test]
    fn the_setters_store_what_they_are_given() {
        let mut effect = effect(1);
        effect.set_music_mode(0x102);
        assert_eq!(effect.music_mode, 2);
        assert!(effect.plays_music());
        effect.set_tint(TintStrength(40), &IntRgb::new(1, 2, 3));
        assert_eq!(effect.tint_strength, TintStrength(40));
        assert_eq!(effect.tint_colour, IntRgb::new(1, 2, 3));
        effect.set_scale(0.5);
        effect.set_intensity(0.25);
        assert_eq!((effect.scale, effect.intensity()), (0.5, 0.25));
        effect.fade_with_distance(&Vec3::new(1.0, 2.0, 3.0), 10.0, 20.0);
        assert!(effect.fades_with_distance);
        assert_eq!((effect.near_squared, effect.far_squared), (100.0, 400.0));
        assert_eq!(effect.fade_centre, Vec3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn the_effect_is_finished_at_a_time_of_0_or_less() {
        let mut effect = effect(1);
        assert!(!effect.is_finished());
        effect.time_left = 0.0;
        assert!(effect.is_finished());
        effect.time_left = -0.5;
        assert!(effect.is_finished());
    }

    #[test]
    fn reset_draws_five_numbers_per_sparkle_second_speed_before_first() {
        let mut world = TestWorld::new();
        world.rng.primary.seed = 77;
        let mut expected = world.rng.clone();
        let mut effect = effect(2);
        effect.light = 9;
        effect.mode = MagicMode::Held;
        effect.dirty = true;
        reset_magic_effect(&mut world, &mut effect);
        assert_eq!(effect.mode, MagicMode::Steady);
        assert!(effect.dirty, "the dirty bit is kept");
        assert_eq!(effect.light, 0);
        assert_eq!(effect.music_mode, 2);
        assert_eq!(effect.tint_strength, TintStrength::NONE);
        assert_eq!(
            (effect.scale, effect.intensity, effect.time_left),
            (1.0, 0.0, 0.0)
        );
        for sparkle in &effect.sparkles {
            let period = expected.next_float_in(0.4, 0.8);
            assert_eq!(sparkle.period, period);
            assert_eq!(sparkle.phase, expected.next_float_in(0.0, period));
            assert_eq!(sparkle.angle, expected.next_float_in(0.0, 359.0));
            assert_eq!(sparkle.turn_speed, expected.next_float_in(8.0, 16.0));
            assert_eq!(sparkle.elevation_speed, expected.next_float_in(8.0, 16.0));
            assert_eq!((sparkle.size, sparkle.elevation), (0.0, 0.0));
        }
        assert_eq!(world.rng, expected);
    }

    #[test]
    fn randomise_draws_six_numbers_per_sparkle() {
        let mut rng = Rng::default();
        rng.primary.seed = 5;
        let mut expected = rng.clone();
        let mut effect = effect(2);
        effect.randomise(&mut rng, 360.0);
        for sparkle in &effect.sparkles {
            let period = expected.next_float_in(0.4, 0.8);
            assert_eq!(sparkle.period, period);
            assert_eq!(sparkle.phase, expected.next_float_in(0.0, period));
            assert_eq!(sparkle.angle, expected.next_float_in(0.0, 359.0));
            assert_eq!(sparkle.elevation, expected.next_float_in(0.0, 360.0));
            assert_eq!(sparkle.turn_speed, expected.next_float_in(8.0, 16.0));
            assert_eq!(sparkle.elevation_speed, expected.next_float_in(8.0, 16.0));
        }
        assert_eq!(rng, expected);
    }

    #[test]
    fn create_allocates_then_fetches_and_takes_the_actors_place() {
        let mut world = TestWorld::new();
        world.framework.actors.get_mut(ACTOR).position = Vec3::new(4.0, 5.0, 6.0);
        create_magic_effect(&mut world, ACTOR, 1, 3, -2);
        assert_eq!(world.calls(), ["allocate", "fetch"]);
        let effect = &world.blocks[&(0, 1)];
        assert_eq!(effect.sparkles.len(), 3);
        assert_eq!(
            (effect.sprite, effect.position),
            (-2, Vec3::new(4.0, 5.0, 6.0))
        );
        assert!(!effect.fades_with_distance);
    }

    #[test]
    #[should_panic(expected = "negative count")]
    fn create_of_a_negative_count_is_a_stop() {
        create_magic_effect(&mut TestWorld::new(), ACTOR, 1, -1, 0);
    }

    #[test]
    fn free_returns_the_light_and_stops_the_music_of_mode_2_only() {
        let mut world = TestWorld::new();
        let mut held = effect(1);
        held.light = 9;
        held.music_mode = 2;
        world.blocks.insert((0, 1), held);
        free_magic_effect(&mut world, ACTOR, 1);
        assert_eq!(
            world.log,
            [
                "fetch(1)",
                "reset_light(9)",
                "fade_music(28, 0, 20000)",
                "stop_track(28)",
                "free(1)"
            ]
        );
        assert!(world.blocks.is_empty());

        let mut world = TestWorld::new();
        let mut quiet = effect(1);
        quiet.music_mode = 1;
        world.blocks.insert((0, 1), quiet);
        free_magic_effect(&mut world, ACTOR, 1);
        assert_eq!(world.log, ["fetch(1)", "free(1)"]);
    }

    #[test]
    #[should_panic(expected = "block is there to free")]
    fn free_of_a_missing_block_is_a_stop() {
        free_magic_effect(&mut TestWorld::new(), ACTOR, 1);
    }

    #[test]
    fn fade_in_steps_the_fades_of_the_started_sparkles() {
        let mut world = TestWorld::new();
        let mut effect = effect(4);
        effect.sparkles = vec![sparkle(0.0), sparkle(0.5), sparkle(0.97), sparkle(0.2)];
        effect.spawned = 2;
        effect.spawn_clock = 0.5;
        assert!(!fade_in_magic_effect(&mut world, &mut effect, 1.0));
        let fades: Vec<f32> = effect.sparkles.iter().map(|s| s.fade).collect();
        assert_eq!(fades, [0.075, 0.5 + 0.0375, 0.97 + 0.02, 0.2]);
        assert_eq!(effect.fade_sum, fades.iter().sum::<f32>());
        assert_eq!(effect.spawned, 2, "half a second of one is 2 of 4");
        assert_eq!(effect.spawn_clock, 1.0);
    }

    #[test]
    fn fade_in_reports_when_all_are_in() {
        let mut world = TestWorld::new();
        let mut effect = effect(2);
        effect.sparkles = vec![sparkle(0.98), sparkle(1.0)];
        effect.spawned = 5;
        assert!(fade_in_magic_effect(&mut world, &mut effect, 1.0));
        assert!(effect.sparkles.iter().all(|s| s.fade == 1.0));
        // A sparkle that is not started yet is not in.
        let mut late = effect.clone();
        late.sparkles[1].fade = 1.0;
        late.spawned = -1;
        assert!(!fade_in_magic_effect(&mut world, &mut late, 1.0));
    }

    #[test]
    fn a_column_sparkle_starts_over_at_the_top_and_keeps_its_size_in_the_fading_modes() {
        let mut world = TestWorld::new();
        let mut steady = effect(1);
        steady.sparkles = vec![MagicSparkle {
            elevation: 124.0,
            elevation_speed: 2.0,
            turn_speed: 400.0,
            fade: 1.0,
            period: 1.0,
            ..MagicSparkle::default()
        }];
        let mut fading = steady.clone();
        fading.mode = MagicMode::FadeIn;
        update_magic_column(
            &mut world,
            &mut steady,
            125.0,
            10.0,
            0,
            1,
            &Vec3::ZERO,
            None,
            None,
        );
        update_magic_column(
            &mut world,
            &mut fading,
            125.0,
            10.0,
            0,
            1,
            &Vec3::ZERO,
            None,
            None,
        );
        for effect in [&steady, &fading] {
            assert_eq!(effect.sparkles[0].elevation, 0.0);
            assert_eq!(
                effect.sparkles[0].angle, 0.0,
                "past 359 the angle starts over"
            );
        }
        assert_eq!(steady.sparkles[0].size, 0.25);
        assert_ne!(fading.sparkles[0].size, 0.25);
    }

    #[test]
    fn a_column_sparkle_stands_at_its_angle_and_height_around_the_centre() {
        let mut world = TestWorld::new();
        let mut effect = effect(1);
        effect.sparkles = vec![MagicSparkle {
            angle: 0.0,
            elevation: 3.0,
            elevation_speed: 1.0,
            fade: 1.0,
            period: 1.0,
            ..MagicSparkle::default()
        }];
        let centre = Vec3::new(100.0, 200.0, 300.0);
        let offset = Vec3::new(1.0, 2.0, 3.0);
        update_magic_column(
            &mut world,
            &mut effect,
            125.0,
            10.0,
            0,
            1,
            &centre,
            Some(&offset),
            None,
        );
        assert_eq!(effect.sparkles[0].position, Vec3::new(101.0, 206.0, 313.0));
        assert_eq!(
            effect.position, offset,
            "the offset becomes the effect's place"
        );
        assert!(
            world.log.is_empty(),
            "a sparkle that is in does not look for the player"
        );
    }

    #[test]
    fn a_sparkle_not_yet_in_is_blended_from_a_point_around_the_player() {
        let mut world = TestWorld::new();
        world.player = Vec3::new(1.0, 1.0, 1.0);
        let mut effect = effect(1);
        effect.mode = MagicMode::Held;
        effect.sparkles = vec![MagicSparkle {
            angle: 0.0,
            elevation: 100.0,
            fade: 0.0,
            period: 1.0,
            ..MagicSparkle::default()
        }];
        update_magic_sphere(&mut world, &mut effect, 0.0, 0, 1, &Vec3::ZERO, None, None);
        assert_eq!(world.log, ["player_position()"]);
        // The point: 40 along +z, 75 high (elevation 100 x 0.75, under 125), plus the player; the
        // fade 0 takes the point whole.
        assert_eq!(effect.sparkles[0].position, Vec3::new(1.0, 76.0, 41.0));
    }

    #[test]
    fn the_blend_brings_the_height_below_the_maximum_by_repeated_subtraction() {
        let mut world = TestWorld::new();
        world.player = Vec3::ZERO;
        let mut moving = sparkle(0.0);
        moving.elevation = 400.0; // x 0.75 = 300: 300 - 125 - 125 = 50
        blend_from_player(&mut world, &mut moving, 125.0, 40.0);
        assert_eq!(moving.position.y, 50.0);
    }

    #[test]
    fn a_sphere_sparkle_brings_its_elevation_below_359_by_whole_turns() {
        let mut world = TestWorld::new();
        let mut effect = effect(1);
        effect.sparkles = vec![MagicSparkle {
            elevation: 1000.0,
            fade: 1.0,
            period: 1.0,
            ..MagicSparkle::default()
        }];
        update_magic_sphere(&mut world, &mut effect, 5.0, 0, 1, &Vec3::ZERO, None, None);
        assert_eq!(effect.sparkles[0].elevation, 280.0);
        assert_eq!(effect.sparkles[0].size, 0.25);
    }

    #[test]
    fn a_range_outside_the_effect_is_a_stop_and_an_empty_range_is_not() {
        let mut world = TestWorld::new();
        let mut effect = effect(2);
        for (first, last) in [(1, 2), (2, 2), (2, 1), (-3, -4), (5, 5)] {
            update_magic_sphere(
                &mut world,
                &mut effect,
                1.0,
                first,
                last,
                &Vec3::ZERO,
                None,
                None,
            );
        }
        for (first, last) in [(0, 3), (-1, 1)] {
            let mut clone = effect.clone();
            let mut other = TestWorld::new();
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                update_magic_column(
                    &mut other,
                    &mut clone,
                    1.0,
                    1.0,
                    first,
                    last,
                    &Vec3::ZERO,
                    None,
                    None,
                )
            }));
            let message = result
                .expect_err("the range is outside")
                .downcast::<&str>()
                .unwrap();
            assert_eq!(*message, "magic sparkle range outside the effect");
        }
    }

    #[test]
    fn the_sparkles_are_animated_by_mode() {
        // Phase 0.25 of a period of 1 is 45 degrees: sin = 0.7071..; x 0.7 + 0.3.
        let wave = sin_degrees(45.0) * 0.7 + 0.3;
        let animate = |mode, fade, progress| {
            let mut world = TestWorld::new();
            let mut s = MagicSparkle {
                phase: -0.25,
                period: 1.0,
                fade,
                ..MagicSparkle::default()
            };
            // The frame step of the world is 0.5: from -0.25 it comes to 0.25.
            animate_sparkle(&mut world, mode, 2.0, &mut s, progress);
            s
        };
        // The scale: fade x 2 + (1 - fade) x 0.25.
        let scale = 1.0 * 2.0 + 0.0 * 0.25;
        assert_eq!(animate(MagicMode::Held, 1.0, 0.5).size, wave * scale);
        assert_eq!(
            animate(MagicMode::FadeIn, 1.0, 0.5).size,
            wave * (0.5 * scale)
        );
        assert_eq!(
            animate(MagicMode::FadeOut, 1.0, 0.25).size,
            wave * ((1.0 - 0.25) * scale)
        );
        let steady = animate(MagicMode::Steady, 0.99, 0.0);
        assert_eq!(
            steady.fade, 1.0,
            "the steady mode counts the fade up, at most to 1"
        );
        assert!(animate(MagicMode::Steady, 0.5, 0.0).fade > 0.5);
        assert_eq!(
            animate(MagicMode::Held, 0.5, 0.0).fade,
            0.5,
            "the held mode does not"
        );
    }

    #[test]
    fn the_phase_goes_round_by_the_period() {
        let mut world = TestWorld::new();
        let mut s = MagicSparkle {
            phase: 0.75,
            period: 1.25,
            fade: 1.0,
            ..MagicSparkle::default()
        };
        animate_sparkle(&mut world, MagicMode::Held, 1.0, &mut s, 0.0);
        assert_eq!(s.phase, 0.0, "0.75 + 0.5 reaches the period exactly");
    }

    #[test]
    fn draw_opens_a_batch_and_draws_the_sparkles_above_the_minimum_size() {
        let mut world = TestWorld::new();
        let mut effect = effect(3);
        effect.sprite = 0x9E4;
        effect.intensity = 0.5;
        effect.sparkles[0].size = 0.005;
        effect.sparkles[1].size = 0.0051;
        effect.sparkles[2].size = 1.0;
        effect.sparkles[2].position = Vec3::new(7.0, 8.0, 9.0);
        draw_magic_effect(&mut world, &mut effect, &mut DisplayList::default());
        assert!(effect.drawn);
        assert_eq!(world.log.len(), 7);
        assert_eq!(
            world.calls(),
            [
                "sprite",
                "combine",
                "begin_batch",
                "keep_small",
                "billboard",
                "billboard",
                "end_batch"
            ]
        );
        assert_eq!(world.log[0], "sprite(2532)");
        assert_eq!(
            world.log[6 - 1],
            "billboard(7, 8, 9, 1, 191)",
            "63.5 + 128 truncated"
        );
    }

    #[test]
    fn the_tint_is_none_for_the_strength_none_and_follows_the_mode() {
        let mut world = TestWorld::new();
        let mut effect = effect(1);
        effect.tint_colour = IntRgb::new(9, 8, 7);
        effect.tint_strength = TintStrength::NONE;
        world.log.clear();
        apply_magic_tint(&mut world, &mut effect, &mut DisplayList::default());
        assert!(world.log.is_empty());
        effect.tint_strength = TintStrength(100);
        for (mode, expected) in [
            (MagicMode::Steady, 100),
            (MagicMode::Held, 100),
            (MagicMode::FadeIn, 50),
            (MagicMode::FadeOut, 50),
        ] {
            effect.mode = mode;
            world.log.clear();
            apply_magic_tint(&mut world, &mut effect, &mut DisplayList::default());
            assert_eq!(world.log, [format!("tint({expected}, 9, 8, 7)")]);
        }
    }

    #[test]
    fn the_tint_fades_with_the_distance_band() {
        let mut effect = effect(1);
        effect.tint_strength = TintStrength(100);
        effect.mode = MagicMode::Held;
        effect.fade_with_distance(&Vec3::ZERO, 10.0, 20.0);
        for (camera_x, expected) in [(9.0, 100), (10.0, 100), (15.0, 58), (20.0, 0), (30.0, 0)] {
            let mut world = TestWorld::new();
            world.camera = Vec3::new(camera_x, 0.0, 0.0);
            apply_magic_tint(&mut world, &mut effect, &mut DisplayList::default());
            assert_eq!(world.calls(), ["main_player", "position_of_player", "tint"]);
            assert_eq!(
                world.log[2],
                format!("tint({expected}, 0, 0, 0)"),
                "camera at {camera_x}"
            );
        }
    }

    #[test]
    fn the_fading_modes_set_the_intensity_from_the_progress_and_mark_a_change() {
        let mut world = TestWorld::new();
        let mut effect = effect(1);
        effect.light = 9;
        effect.light_colour = IntRgb::new(100, 100, 100);
        effect.mode = MagicMode::FadeIn;
        update_magic_effect(&mut world, &mut effect);
        assert_eq!(effect.intensity, 0.5);
        assert_eq!(
            world.log,
            ["light_colour(9, 50, 50, 50)"],
            "a change reaches the light"
        );
        assert_eq!(effect.time_left, 0.5, "the time step is a half second");
        world.log.clear();
        effect.mode = MagicMode::FadeOut;
        effect.time_left = 1.0;
        effect.intensity = 0.5;
        update_magic_effect(&mut world, &mut effect);
        assert_eq!(effect.intensity, 0.5);
        assert!(world.log.is_empty(), "unchanged: the light is not touched");
        effect.mode = MagicMode::Held;
        effect.intensity = 0.25;
        update_magic_effect(&mut world, &mut effect);
        assert_eq!(effect.intensity, 0.25, "held and steady keep the intensity");
    }

    #[test]
    fn a_dirty_effect_with_a_light_sets_the_light_colour_by_the_intensity() {
        let mut world = TestWorld::new();
        let mut effect = effect(1);
        effect.mode = MagicMode::Held;
        effect.light = 9;
        effect.dirty = true;
        effect.intensity = 0.5;
        effect.light_colour = IntRgb::new(200, 100, 50);
        update_magic_effect(&mut world, &mut effect);
        assert_eq!(world.log, ["light_colour(9, 100, 50, 25)"]);
        assert!(!effect.dirty);
        let mut unlit = effect.clone();
        unlit.light = 0;
        unlit.dirty = true;
        let mut quiet = TestWorld::new();
        update_magic_effect(&mut quiet, &mut unlit);
        assert!(quiet.log.is_empty());
        assert!(!unlit.dirty);
    }

    #[test]
    fn a_drawn_effect_fades_the_music_to_the_intensity_and_the_distance() {
        let mut effect = effect(1);
        effect.mode = MagicMode::Held;
        effect.drawn = true;
        effect.intensity = 0.5;
        effect.music_mode = 2;
        let mut world = TestWorld::new();
        update_magic_effect(&mut world, &mut effect);
        assert_eq!(world.log, ["fade_music(28, 10000, 500)"]);
        assert!(!effect.drawn);
        // Not drawn, quiet, or too faint: no music call.
        let changes: [fn(&mut MagicEffect); 3] = [
            |e| e.drawn = false,
            |e| e.music_mode = 1,
            |e| e.intensity = 0.1,
        ];
        for change in changes {
            let mut other = effect.clone();
            other.drawn = true;
            other.music_mode = 2;
            other.intensity = 0.5;
            change(&mut other);
            let mut world = TestWorld::new();
            update_magic_effect(&mut world, &mut other);
            assert!(world.log.is_empty());
        }
        // With the distance fade: the squared distance 225 between 100 and 400 leaves 0.5833.
        effect.drawn = true;
        effect.fade_with_distance(&Vec3::ZERO, 10.0, 20.0);
        let mut world = TestWorld::new();
        world.camera = Vec3::new(15.0, 0.0, 0.0);
        update_magic_effect(&mut world, &mut effect);
        assert_eq!(world.log[2], "fade_music(28, 5833, 500)");
    }

    #[test]
    fn create_light_sets_colour_position_and_radii_in_that_order() {
        let mut world = TestWorld::new();
        let mut effect = effect(1);
        effect.intensity = 1.0;
        create_magic_light(
            &mut world,
            &mut effect,
            &Vec3::new(1.0, 2.0, 3.0),
            &[10.0, 20.0],
            &IntRgb::new(255, 0, 100),
        );
        assert_eq!(effect.light, 5);
        assert_eq!(effect.light_colour, IntRgb::new(255, 0, 100));
        assert_eq!(
            world.log,
            [
                "allocate_light()",
                "light_colour(5, 255, 0, 100)",
                "light_position(5, 1)",
                "light_radii(5, 10, 20)"
            ]
        );
        world.log.clear();
        set_magic_light_position(&mut world, &effect, &Vec3::new(9.0, 0.0, 0.0));
        assert_eq!(world.log, ["light_position(5, 9)"]);
    }
}
